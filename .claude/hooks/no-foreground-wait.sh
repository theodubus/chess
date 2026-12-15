#!/usr/bin/env bash
#
# Hook PreToolUse : refuse une attente au premier plan (D-0074, D-0075).
#
# Un appel d'outil occupe le tour jusqu'à sa fin, et un message que Théo
# envoie pendant ce temps attend la fin du tour. Le 12 déc. 2026, Théo en a
# fait une consigne (C-0014) : une CI, un run ou un match s'attend en
# arrière-plan. Le 14 déc., la consigne a rechuté huit fois dans une même
# session, toujours sous la même forme : une boucle d'attente au premier
# plan, « tant que la CI n'a pas fini, attendre », pour enchaîner l'étape
# suivante sans rendre la main (J-2026-12-14-D, J-2026-12-14-E). Une règle
# écrite n'avait pas suffi ; ce script l'applique.
#
# Il refuse une commande Bash lancée au premier plan qui contient :
#   - une boucle `while`, `until` ou `for` dont la condition ou le corps
#     appelle `sleep` ;
#   - `gh run watch`, ou `gh pr checks … --watch`, qui suivent un run
#     jusqu'à sa fin.
# Il laisse passer la même commande en arrière-plan (`run_in_background`),
# l'outil `Monitor`, une boucle sans `sleep`, un `sleep` seul (que Claude
# Code juge déjà) et le texte d'un document en ligne (`<<EOF`), qui n'est
# pas du shell : un programme Python peut y faire `sleep` dans un `while`.
#
# Hors de son modèle, et voulu : une commande longue qui travaille sans
# attendre, un script qui attend à l'intérieur de lui-même, une boucle
# écrite dans un fichier puis lancée, un `sleep` caché entre guillemets
# doubles. L'agent coopère ; le hook vise le réflexe qui a rechuté, pas un
# contournement délibéré.
#
# La commande est découpée en mots par `shlex`, guillemets compris, et seul
# un mot en POSITION DE COMMANDE compte : `grep sleep` dans une boucle passe,
# `echo 'sleep 5'` aussi. Si le découpage échoue (guillemet non fermé), le
# hook se tait : un garde-fou qui crie à tort finit par être désarmé.

set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
ENTREE="$(cat)"

# Trace de déclenchement, comme `no-fabricated-sha.sh` : « ce hook est-il
# chargé ? » devient un fichier à lire. Le libellé le distingue de celui du
# SHA. L'auto-test met SHALLOWRED_HOOK_SELFTEST et n'écrit rien.
if [[ -z "${SHALLOWRED_HOOK_SELFTEST:-}" ]]; then
  {
    printf '%s  %s\n' "$(date -Is)" "PreToolUse attente" >> "$ROOT/.claude/hooks-fired.log"
  } 2>/dev/null || true
fi

command -v python3 > /dev/null 2>&1 || exit 0

PROGRAMME="$(cat <<'PY'
import json
import re
import shlex
import sys

def mots(commande):
    """Les mots de la commande, les documents en ligne retirés.

    Un document en ligne (`<<EOF` … `EOF`) n'est pas du shell : son texte
    part sur l'entrée d'un programme. Ses lignes sont retirées avant le
    découpage, le délimiteur gardé pour que la ligne de commande reste.
    """
    lignes = commande.split("\n")
    gardees = []
    fin = None
    for ligne in lignes:
        if fin is not None:
            if (ligne.strip() if fin[1] else ligne) == fin[0]:
                fin = None
            continue
        gardees.append(ligne)
        # `<<<` est une chaîne en ligne, pas un document : elle ne s'ouvre pas.
        m = re.search(r"(?<!<)<<(?!<)(-?)\s*(['\"]?)([A-Za-z_][A-Za-z0-9_]*)\2", ligne)
        if m:
            fin = (m.group(3), m.group(1) == "-")
    # Une fin de ligne sépare deux commandes : un `;` la suit. Elle reste,
    # parce qu'elle seule clôt un commentaire `#` ; sans elle, un commentaire
    # en tête rendait invisible toute la boucle qui le suit (revue de L-0037).
    texte = "\n".join(gardees).replace("\n", "\n ; ")
    lexer = shlex.shlex(texte, posix=True, punctuation_chars=True)
    lexer.whitespace_split = True
    return list(lexer)

def separateur(mot):
    """Un mot après lequel commence une nouvelle commande."""
    if mot and all(c in "();<>|&" for c in mot):
        return any(c in mot for c in ";|()") or mot in ("&", "&&")
    return False

# Après ces mots réservés, le mot suivant est encore une commande.
PREFIXES = {"do", "then", "else", "elif", "if", "while", "until", "!", "{", "}", "time"}
BOUCLES = {"while", "until", "for", "select"}
AFFECTATION = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*=")

def motif(commande):
    """Le motif d'attente que contient la commande, ou None."""
    try:
        liste = mots(commande)
    except ValueError:
        return None
    ouvertes = 0          # boucles ouvertes, pas encore fermées par `done`
    en_tete = True        # le mot courant est-il en position de commande ?
    i = 0
    while i < len(liste):
        mot = liste[i]
        if separateur(mot):
            en_tete = True
            i += 1
            continue
        if en_tete:
            if mot in BOUCLES:
                ouvertes += 1
            elif mot == "done" and ouvertes:
                ouvertes -= 1
            elif mot == "sleep" and ouvertes:
                return "une boucle `while`, `until` ou `for` qui fait `sleep`"
            elif mot == "gh":
                suite = []
                for autre in liste[i + 1:]:
                    if separateur(autre):
                        break
                    suite.append(autre)
                if suite[:2] == ["run", "watch"]:
                    return "`gh run watch`"
                if suite[:2] == ["pr", "checks"] and "--watch" in suite:
                    return "`gh pr checks --watch`"
            en_tete = mot in PREFIXES or bool(AFFECTATION.match(mot))
        i += 1
    return None

try:
    entree = json.load(sys.stdin)
except ValueError:
    sys.exit(0)
if not isinstance(entree, dict) or entree.get("tool_name") != "Bash":
    sys.exit(0)
outil = entree.get("tool_input") or {}
if not isinstance(outil, dict) or outil.get("run_in_background") is True:
    sys.exit(0)
commande = outil.get("command")
if not isinstance(commande, str):
    sys.exit(0)
trouve = motif(commande)
if trouve is None:
    sys.exit(0)
raison = (
    "Attente au premier plan : " + trouve + ". Tant qu'elle dure, un message "
    "de Théo reste en file (C-0014, D-0074). La relancer en arrière-plan "
    "(`run_in_background: true`) ou par l'outil `Monitor`, puis rendre la "
    "main : la fin de l'attente réveille l'agent."
)
print(json.dumps({"hookSpecificOutput": {
    "hookEventName": "PreToolUse",
    "permissionDecision": "deny",
    "permissionDecisionReason": raison,
}}, ensure_ascii=False))
PY
)"

printf '%s' "$ENTREE" | python3 -c "$PROGRAMME" 2>/dev/null
exit 0
