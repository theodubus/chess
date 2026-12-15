#!/usr/bin/env bash
#
# Auto-test des hooks de projet.
#
#   tools/verify-hooks.sh
#
# Deux questions distinctes, et le script répond aux deux.
#
#   1. Les SCRIPTS font-ils ce qu'ils annoncent ? — les cas ci-dessous.
#   2. Claude Code les a-t-il CHARGÉS ? — un script ne peut pas le dire de
#      lui-même, puisqu'il ne tourne que s'il a été chargé. Chaque
#      déclenchement réel laisse donc une trace datée dans
#      `.claude/hooks-fired.log`, et ce script la rapporte.
#
# La question 2 ne se règle PAS par `/hooks` : cette commande n'existe pas dans
# toutes les versions. Vérifié le 15 sept. 2026 — chez Théo, `/hooks` ne
# propose que la skill `session-start-hook`, qui n'a rien à voir. La trace sur
# disque est la seule réponse portable, et elle se lit depuis un téléphone.
#
# Ce que la trace a d'ailleurs immédiatement démenti : j'avais affirmé qu'un
# `.claude/` créé après le démarrage d'une session n'était pas chargé par
# cette session-là. **C'est faux** — le hook PreToolUse s'est déclenché sur
# l'appel d'outil suivant, dans la session même qui venait de l'écrire. Une
# affirmation de plus qui ne valait rien tant qu'elle n'était pas observée.

set -uo pipefail

# Sans locale UTF-8, `${#mot}` compte les OCTETS : « critères » y vaut 9 au lieu
# de 8, et chaque accent décale une colonne. Le conteneur ne définit ni LANG ni
# LC_ALL, d'où ce réglage explicite.
export LC_ALL=C.UTF-8

# Empêche les hooks d'écrire leur trace pendant leur propre test : sinon le
# rapport ci-dessous répondrait « oui, ils tournent » à cause du test.
export SHALLOWRED_HOOK_SELFTEST=1
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

ECHECS=()
LANCES=0
# Nombre de cas attendus. Un cas qui disparaît doit faire échouer le script :
# c'est arrivé une fois, un `>/dev/null` mal placé ayant redirigé le `printf`
# de cette fonction en même temps que la commande, et trois cas se sont tus.
ATTENDUS=47

cas() {
  local nom="$1"; shift
  LANCES=$(( LANCES + 1 ))
  printf '  %s%*s' "$nom" $(( 52 - ${#nom} )) ''
  # La sortie de la commande est étouffée ICI, jamais à l'appel : un
  # redirecteur posé sur `cas` emporterait aussi l'affichage.
  if "$@" > /dev/null 2>&1; then
    printf 'ok\n'
  else
    printf 'ECHEC\n'
    ECHECS+=("$nom")
  fi
}

sha_muet() {  # le hook ne doit RIEN dire
  local sortie
  sortie="$(printf '%s' "$1" | .claude/hooks/no-fabricated-sha.sh)"
  [[ -z "$sortie" ]]
}
sha_refuse() {  # le hook doit refuser
  local sortie
  sortie="$(printf '%s' "$1" | .claude/hooks/no-fabricated-sha.sh)"
  [[ "$(jq -r '.hookSpecificOutput.permissionDecision // empty' <<< "$sortie")" == "deny" ]]
}

# L'entrée que Claude Code donne au hook pour un appel de Bash : la commande,
# au premier plan, ou en arrière-plan si le second argument vaut `true`.
appel_bash() {
  jq -nc --arg c "$1" --argjson fond "${2:-false}" \
    '{tool_name: "Bash", tool_input: {command: $c, run_in_background: $fond}}'
}
attente_muet() {  # le hook ne doit RIEN dire
  local sortie
  sortie="$(appel_bash "$@" | .claude/hooks/no-foreground-wait.sh)"
  [[ -z "$sortie" ]]
}
attente_refuse() {  # le hook doit refuser
  local sortie
  sortie="$(appel_bash "$@" | .claude/hooks/no-foreground-wait.sh)"
  [[ "$(jq -r '.hookSpecificOutput.permissionDecision // empty' <<< "$sortie")" == "deny" ]]
}

echo "auto-test des hooks"
echo

echo "  configuration"
cas "settings.json est du JSON valide"        jq -e . .claude/settings.json
# Depuis D-0009 (13 nov. 2026), le démarrage et la fin de tour n'ont plus que
# les hooks du socle ; chess garde le sien avant chaque outil. Chaque cas
# cherche son hook dans toute la liste de son moment, jamais à une place :
# un ordre de déclaration n'est pas une règle. Les deux cas « ne … plus »
# exigent l'absence des anciens, que Théo a retirés le 16 nov. (B-0034) :
# ils échouaient jusque-là, ce qui empêchait de fusionner une documentation
# qui les disait déjà partis.
cas "la fin de tour lance les contrôles du socle" bash -c 'jq -re ".hooks.Stop[].hooks[].command" .claude/settings.json | grep -q "socle hook stop"'
cas "avant chaque outil, les refus du socle"  bash -c 'jq -re ".hooks.PreToolUse[].hooks[].command" .claude/settings.json | grep -q "socle hook pre-tool-use"'
cas "le démarrage lance l'état du socle"      bash -c 'jq -re ".hooks.SessionStart[].hooks[].command" .claude/settings.json | grep -q "socle hook session-start"'
cas "avant chaque outil, le refus du SHA"     bash -c 'jq -re ".hooks.PreToolUse[].hooks[].command" .claude/settings.json | grep -q "no-fabricated-sha.sh"'
cas "le démarrage ne lance plus tools/etat.sh" bash -c '! jq -re ".hooks.SessionStart[].hooks[].command" .claude/settings.json | grep -q "tools/etat.sh"'
cas "la fin de tour n'a plus l'ancien hook"   bash -c '! jq -re ".hooks.Stop[].hooks[].command" .claude/settings.json | grep -q "verify-on-stop.sh"'
cas "tools/etat.sh rend un état non vide"     bash -c 'tools/etat.sh | grep -q "non fusionné dans main"'
cas "le script du hook est exécutable"       bash -c '[[ -x .claude/hooks/no-fabricated-sha.sh ]]'
cas "sa syntaxe est correcte"                 bash -c 'bash -n .claude/hooks/no-fabricated-sha.sh'
# Le hook d'attente, déclaré par Théo le 15 déc. 2026 (T-0065, D-0079). Sa
# commande se cherche dans toute la liste, comme celle du SHA, mais dans les
# seuls blocs dont le motif accepte l'outil Bash : déclaré sur un autre outil,
# le hook ne verrait jamais une commande, et ne refuserait rien sans que rien
# ne casse. Le motif se lit en expression ancrée, plus strict que Claude Code :
# un motif vide ou « * », qu'il lit comme « tous les outils », ferait échouer
# ce cas — un rouge visible, jamais un faux vert.
cas "avant chaque outil Bash, le refus d'une attente" bash -c 'jq -re ".hooks.PreToolUse[] | select((.matcher // \".*\") as \$m | \"Bash\" | test(\"^(?:\" + \$m + \")\$\")) | .hooks[].command" .claude/settings.json | grep -q "no-foreground-wait.sh"'
cas "le script d'attente est exécutable"     bash -c '[[ -x .claude/hooks/no-foreground-wait.sh ]]'
cas "la syntaxe du script d'attente"          bash -c 'bash -n .claude/hooks/no-foreground-wait.sh'

echo
echo "  hook « SHA fabriqué »"
VRAI="$(git rev-parse HEAD)"
FAUX="${VRAI:0:7}$(printf '0%.0s' $(seq 1 33))"
cas "un SHA réel passe"                       sha_muet "{\"tool_input\":{\"sha\":\"$VRAI\"}}"
cas "un SHA fabriqué est refusé"              sha_refuse "{\"tool_input\":{\"sha\":\"$FAUX\"}}"
cas "un hash au préfixe inconnu passe"        sha_muet '{"tool_input":{"h":"ffffffffffffffffffffffffffffffffffffffff"}}'
cas "une commande sans hexadécimal passe"     sha_muet '{"tool_input":{"command":"ls -la"}}'
cas "un SHA fabriqué imbriqué est refusé"     sha_refuse "{\"tool_input\":{\"a\":{\"b\":[\"$FAUX\"]}}}"

echo
echo "  hook « attente au premier plan »"
# Les huit attentes du 14 déc. 2026, telles qu'elles ont été lancées
# (J-2026-12-14-E) : quatre `until`, quatre `for`, toutes avec `sleep`. La
# septième n'y est décrite que comme « la même que 6, suivie de la lecture
# des check-runs de la tête » : elle est reconstruite ainsi. Refusées au
# premier plan, passées en arrière-plan (D-0074, D-0075).
ATTENTES=()
while IFS= read -r ligne; do
  ATTENTES+=("$ligne")
done <<'HUIT'
until grep -q '^rc=' $S/verify-e125t.log; do sleep 5; done; grep -vE '^\s*$' $S/verify-e125t.log | tail -12
until grep -q '^rc=' $S/verify-e25n.log; do sleep 5; done; grep -vE '^\s*$' $S/verify-e25n.log | tail -6
until grep -q '^rc=' $S/push2.log; do sleep 5; done; tail -6 $S/push2.log
cd /home/user/chess && until [ "$(gh api repos/theodubus/chess/actions/runs/49309395126 --jq .status)" = completed ]; do sleep 20; done; gh api repos/theodubus/chess/actions/runs/49309395126 --jq '{conclusion, updated_at}'
f=<le compte rendu du relecteur>; for i in $(seq 1 60); do now=$(date +%s); m=$(stat -c %Y $f 2>/dev/null || echo $now); if [ $((now-m)) -gt 240 ]; then echo "inactif depuis $((now-m)) s"; break; fi; sleep 10; done; date -u +%H:%M; stat -c '%s octets' $f
cd /home/user/chess; sha=$(git rev-parse 0261e880); for i in $(seq 1 13); do s=$(gh api "repos/theodubus/chess/actions/runs?head_sha=$sha&per_page=30" --jq '.workflow_runs[] | "\(.name): \(.status) \(.conclusion // "-")"' | sort); if [ -n "$s" ] && ! echo "$s" | grep -qE 'in_progress|queued|waiting|pending'; then break; fi; sleep 40; done; echo "$s"; date -u +%H:%M
cd /home/user/chess; sha=$(git rev-parse 0261e880); for i in $(seq 1 13); do s=$(gh api "repos/theodubus/chess/actions/runs?head_sha=$sha&per_page=30" --jq '.workflow_runs[] | "\(.name): \(.status) \(.conclusion // "-")"' | sort); if [ -n "$s" ] && ! echo "$s" | grep -qE 'in_progress|queued|waiting|pending'; then break; fi; sleep 40; done; echo "$s"; date -u +%H:%M; gh api "repos/theodubus/chess/commits/$sha/check-runs" --jq '.check_runs[] | "\(.name): \(.conclusion)"'
cd /home/user/chess; sha=e5726dcc296f3d08ca324430a1d9956de02b77bc; for i in $(seq 1 14); do s=$(gh api "repos/theodubus/chess/actions/runs?head_sha=$sha&per_page=30" --jq '.workflow_runs[] | "\(.name) (\(.event)): \(.status) \(.conclusion // "-")"' | sort); if [ -n "$s" ] && ! echo "$s" | grep -qE 'in_progress|queued|waiting|pending'; then break; fi; sleep 40; done; echo "$s"; date -u +%H:%M
HUIT
for n in "${!ATTENTES[@]}"; do
  cas "attente $((n + 1)) du 14 déc. refusée"    attente_refuse "${ATTENTES[$n]}"
done
for n in "${!ATTENTES[@]}"; do
  cas "attente $((n + 1)) du 14 déc. en arrière-plan" attente_muet "${ATTENTES[$n]}" true
done
cas "une boucle while sur sleep est refusée"  attente_refuse 'while sleep 5; do test -f x && break; done'
cas "une boucle sur plusieurs lignes aussi"   attente_refuse "$(printf 'while true\ndo\n  sleep 2\ndone')"
cas "même précédée d'un commentaire"          attente_refuse "$(printf "# l'attente de la CI\nuntil test -f x; do\n  sleep 5\ndone")"
cas "un sleep après une boucle imbriquée"     attente_refuse 'for i in 1 2; do for j in 3; do echo; done; sleep 1; done'
cas "gh run watch est refusé"                 attente_refuse 'gh run watch 123'
cas "gh pr checks --watch est refusé"         attente_refuse 'gh pr checks 5 --watch'
cas "une boucle de lecture sans sleep passe"  attente_muet 'for f in engine/src/*.rs; do grep -c fn "$f"; done'
cas "le mot sleep en argument passe"          attente_muet 'for f in *.sh; do grep -n sleep "$f"; done'
cas "sleep entre apostrophes passe"           attente_muet "for f in a; do echo 'sleep 5'; done"
cas "un sleep seul passe"                     attente_muet 'sleep 5; ls'
cas "un sleep après la boucle passe"          attente_muet 'for i in 1 2; do echo $i; done; sleep 1'
cas "un document en ligne Python passe"       attente_muet "$(printf "python3 - <<'EOF'\nwhile True:\n    sleep(1)\nEOF\necho fini")"
cas "un autre outil que Bash passe"           bash -c '[[ -z "$(jq -nc "{tool_name: \"Monitor\", tool_input: {command: \"while true; do sleep 1; done\"}}" | .claude/hooks/no-foreground-wait.sh)" ]]'

echo
echo "  les hooks se sont-ils déclenchés pour de vrai ?"
TRACE=".claude/hooks-fired.log"
# Seuls les hooks d'avant chaque outil écrivent encore cette trace. L'ancien
# hook de fin de tour, retiré le 16 nov. 2026 (D-0012), y a laissé des lignes
# « Stop » qui ne prouvent plus rien : on ne compte que celles du SHA, qui
# finissent par « PreToolUse », celles du hook d'attente portant un libellé.
VUS="$(grep -E '  PreToolUse$' "$TRACE" 2>/dev/null)"
ATTENTE_VUS="$(grep -E '  PreToolUse attente$' "$TRACE" 2>/dev/null)"
if [[ -n "$VUS" ]]; then
  echo "    OUI — Claude Code a chargé et exécuté le hook de chess."
  echo "    (ceux du socle tracent dans .git/socle/hooks.log, que « socle state » compte)"
  echo "    dernier déclenchement : $(tail -1 <<< "$VUS")"
  echo "    déclenchements enregistrés : $(grep -c '' <<< "$VUS")"
else
  echo "    PAS ENCORE — aucune trace du hook d'avant chaque outil dans $TRACE."
  echo "    Soit Claude Code ne l'a pas chargé, soit aucun appel à Bash, Edit,"
  echo "    Write ou aux outils GitHub n'a eu lieu depuis. Relancer ce script"
  echo "    après un tel appel tranche."
fi
if [[ -n "$ATTENTE_VUS" ]]; then
  echo "    hook d'attente : $(grep -c '' <<< "$ATTENTE_VUS") déclenchement(s), dernier : $(tail -1 <<< "$ATTENTE_VUS")"
else
  echo "    hook d'attente : aucune trace — déclaré, il trace chaque appel de Bash :"
  echo "    Claude Code ne l'a pas chargé, ou aucun appel de Bash n'a eu lieu depuis."
fi

echo
if (( LANCES != ATTENDUS )); then
  echo "ECHEC — $LANCES cas exécutés, $ATTENDUS attendus."
  echo "Un cas a disparu en silence : c'est plus grave qu'un cas qui échoue."
  exit 1
fi

if [[ ${#ECHECS[@]} -eq 0 ]]; then
  echo "LES SCRIPTS FONT CE QU'ILS ANNONCENT"
  exit 0
fi
echo "ECHEC — ${#ECHECS[@]} cas : ${ECHECS[*]}"
exit 1
