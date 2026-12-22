"""Ce qu'un lot a coûté, la part qu'en a prise le socle, et ses refus à classer (B-0132).

    python3 tools/mesure-lot.py extraire <sortie.tsv>
    python3 tools/mesure-lot.py mesurer <L-NNNN> [source.tsv | transcription.jsonl …]

**Les sources vivent dans le conteneur**, qu'un changement de session rend : la
transcription de Claude Code et `.git/socle/hooks.log`. `extraire` en garde
l'essentiel avant de passer la main, une ligne par appel du modèle et une par
refus d'un hook : heures, jetons, outils et les soixante-dix premiers signes de
leur commande ou de leur chemin, jamais une réponse ni un résultat. `mesurer`
lit ces extraits, des transcriptions, ou, sans source, la session en cours.

`socle consumption` dit ce qu'une SESSION a coûté et ce que le socle y injecte.
Il ne connaît ni les lots, ni les refus un par un, ni les appels qu'une
procédure prend : c'est ce que cet outil ajoute, rien d'autre.

**Un appel du modèle se compte une fois**, dans la première nature qui lui va :
un skill du socle, une commande du socle, un outil de session (titres, réveils,
archivage : les procédures du socle les demandent), la mémoire, puis le travail.
Un appel qui mêle une commande du socle et du travail va donc au socle : sa part
est un majorant sur ce point. Dans un extrait d'avant le 22 déc. 2026, elle est
aussi un minorant : la commande y est coupée, et le chemin d'une écriture n'y
est pas. **Un appel que le socle a refusé compte dans sa part, quelle que soit
sa nature** : l'appel fait avant le refus, à une seconde près, la trace étant à
la seconde. Un refus d'un autre hook, ceux de chess, se liste sans y compter.

**Une session qui mène deux lots compte entière dans chacun** : rien dans une
transcription ne dit pour lequel un appel travaille. Le rapport donne chaque
source à part, pour qu'on puisse en juger.

Le coût pondéré ramène les jetons à de l'entrée non cachée, aux poids de `socle
consumption` : lecture 0,1, écriture 2 pour une heure et 1,25 pour cinq minutes,
celle des sous-agents, sortie 5. C'est une hypothèse, celle du tarif public.
"""
import datetime
import json
import os
import pathlib
import re
import sys

RACINE = pathlib.Path(__file__).resolve().parent.parent
ENTETE = "source\theure\tsous-agent\tentrée\tcache lu\tcache écrit\tsortie\toutils\tnature\tdont cinq minutes"
SIGNES = 70

SESSION = (r"set_session_title|set_session_tags|send_later|(?:list|create|update|delete|fire)_triggers?"
           r"|(?:archive|unarchive|get|list|create)_sessions?|list_events")
# L'ordre compte : la première nature qui convient à l'un des outils d'un appel l'emporte.
NATURES = [
    ("skill du socle", re.compile(r"Skill:socle-")),
    ("commande du socle", re.compile(r"Bash:.*\.socle/socle\s", re.S)),
    ("outil de session", re.compile(rf"mcp__claude-code-remote__(?:{SESSION})\b")),
    ("mémoire", re.compile(r"(?:Bash|Edit|Write):.*(?:\bmemory/|\.socle/)", re.S)),
    ("écriture, chemin non gardé", re.compile(r"(?:Edit|Write)(?:=|$)")),
]
SOCLE = ("skill du socle", "commande du socle")
AUTOUR = ("outil de session", "mémoire")
TRAVAIL, TEXTE = "travail", "réponse sans outil"

# Anthropic a doublé les quotas du 21 déc. 2026 au 4 janv. 2027 (C-0025) : un
# point de fenêtre y vaut deux fois plus de jetons.
DOUBLES = ("2026-12-21", "2027-01-04")


class Refus(Exception):
    """Une source qui ne se lit pas : le dire vaut mieux qu'un compte à zéro."""


def nature(outils):
    """La nature d'un appel, d'après ses outils, chacun « Nom:commande »."""
    if not outils:
        return TEXTE
    for nom, motif in NATURES:
        if any(motif.match(o) for o in outils):
            return nom
    return TRAVAIL


def cout(appel):
    return (appel["entree"] + 2 * appel["ecrit"] - 0.75 * appel["cinq"] + 0.1 * appel["lu"]
            + 5 * appel["sortie"])


def refuses_par_le_socle(appels, refus):
    """Les appels que le socle a refusés : pour chaque refus, le dernier appel
    fait avant lui. Deux refus d'un même appel n'en font qu'un."""
    trouves = []
    for r in (r for r in refus if r["origine"] == "socle"):
        borne = instant(r["heure"]) + datetime.timedelta(seconds=1)
        avant = [a for a in appels if instant(a["heure"]) <= borne]
        if avant:
            dernier = max(avant, key=lambda a: instant(a["heure"]))
            if not any(dernier is a for a in trouves):
                trouves.append(dernier)
    return trouves


def instant(texte):
    h = datetime.datetime.fromisoformat(texte.strip().replace("Z", "+00:00"))
    return h if h.tzinfo else h.replace(tzinfo=datetime.timezone.utc)


def _outil(bloc):
    entree = bloc.get("input") or {}
    detail = entree.get("command") or entree.get("file_path") or entree.get("skill") or ""
    detail = " ".join(str(detail).replace(f"{RACINE}/", "").split())
    return f"{bloc.get('name')}:{detail}" if detail else str(bloc.get("name"))


def lire_conversation(chemin, sous_agent):
    """Les appels d'un fichier de transcription, et les refus que ses hooks y
    ont laissés. Une réponse en plusieurs blocs répète son `requestId` et son
    usage : un seul appel, dont les outils s'ajoutent."""
    appels, refus, par_outil = {}, [], {}
    for ligne in chemin.read_text(encoding="utf-8").splitlines():
        try:
            o = json.loads(ligne)
        except json.JSONDecodeError:
            continue  # la dernière ligne d'une session qui écrit encore
        message = o.get("message") or {}
        blocs = message.get("content") if isinstance(message.get("content"), list) else []
        if o.get("type") == "assistant" and message.get("usage") and message.get("model") != "<synthetic>":
            u = message["usage"]
            total, cache = u.get("cache_creation_input_tokens") or 0, u.get("cache_creation") or {}
            cinq = cache.get("ephemeral_5m_input_tokens")
            if cinq is None:
                cinq = total - (cache.get("ephemeral_1h_input_tokens") or 0)
            a = appels.setdefault(o.get("requestId") or o.get("uuid"), {
                "heure": o["timestamp"], "sous_agent": sous_agent, "entree": u.get("input_tokens") or 0,
                "lu": u.get("cache_read_input_tokens") or 0, "ecrit": total, "cinq": cinq,
                "sortie": 0, "outils": [], "issues": []})
            # la sortie croît d'un bloc à l'autre, la dernière est entière
            a["sortie"] = max(a["sortie"], u.get("output_tokens") or 0)
            for b in blocs:
                if b.get("type") == "tool_use":
                    par_outil[b.get("id")] = (a, len(a["outils"]))
                    a["outils"].append(_outil(b))
                    a["issues"].append("sans réponse")
        elif o.get("type") == "user":
            for b in blocs:
                if b.get("type") != "tool_result":
                    continue
                if b.get("tool_use_id") in par_outil:
                    a, i = par_outil[b["tool_use_id"]]
                    a["issues"][i] = "erreur" if b.get("is_error") else "ok"
                contenu = b.get("content")
                if isinstance(contenu, list):
                    contenu = "".join(c.get("text", "") for c in contenu if isinstance(c, dict))
                vu = re.match(r"PreToolUse:(\S+) hook error: (.*)", str(contenu or ""), re.S)
                if b.get("is_error") and vu:
                    refus.append({"heure": o["timestamp"], "etage": f"PreToolUse:{vu[1]}",
                                  "detail": " ".join(vu[2].split())[:160]})
    return list(appels.values()), refus


def lire_transcription(chemin, trace):
    """Une session : sa conversation, ses sous-agents, et les refus. Ceux d'un
    outil se lisent dans la transcription, qui a aussi ceux des hooks de chess ;
    ceux de la fin de tour et de git, dans la trace du socle, qui ne nomme pas
    la session des hooks de git : ils comptent s'ils tombent pendant elle."""
    appels, refus = lire_conversation(chemin, "")
    for sous in sorted((chemin.parent / chemin.stem / "subagents").glob("*.jsonl")):
        a, r = lire_conversation(sous, sous.stem)
        appels, refus = appels + a, refus + r
    if not appels:
        raise Refus(f"{chemin} : aucun appel du modèle")
    appels.sort(key=lambda a: instant(a["heure"]))
    for a in appels:
        a["nature"] = nature(a["outils"])
        a["texte"] = " | ".join(f"{o[:o.find(':') + 1 + SIGNES]}={i}" for o, i in zip(a["outils"], a["issues"]))
    debut, fin = instant(appels[0]["heure"]), instant(appels[-1]["heure"]) + datetime.timedelta(minutes=10)
    lignes = trace.read_text(encoding="utf-8").splitlines() if trace.is_file() else []
    traces = []  # les refus d'un outil que le socle a tracés : les autres viennent d'un autre hook
    for ligne in lignes:
        heure, evenement, session, source = (ligne.split("\t") + ["", "", ""])[:4]
        etage, _, detail = source.partition(":")
        if evenement != "Refus":
            continue
        if etage == "PreToolUse":
            traces += [instant(heure)] if session == chemin.stem else []
        elif session == chemin.stem or (not session and debut <= instant(heure) <= fin):
            refus.append({"heure": heure, "etage": etage, "detail": detail, "origine": "socle"})
    for r in refus:
        proche = any(abs(instant(r["heure"]) - t) <= datetime.timedelta(seconds=3) for t in traces)
        r.setdefault("origine", "socle" if proche else "autre hook")
    refus.sort(key=lambda r: instant(r["heure"]))
    return appels, refus


def ecrire_extrait(appels, refus):
    lignes = [ENTETE]
    for a in appels:
        lignes.append("\t".join(["modèle", a["heure"], a["sous_agent"] or "non", str(a["entree"]), str(a["lu"]),
                                 str(a["ecrit"]), str(a["sortie"]), a["texte"], a["nature"], str(a["cinq"])]))
    for r in refus:
        lignes.append("\t".join(["refus", r["heure"], "", "", "", "", "", f"{r['etage']}:{r['detail']}",
                                 r["origine"], ""]))
    return "\n".join(lignes) + "\n"


def lire_extrait(chemin):
    """Un extrait d'`extraire`, ou l'un des trois écrits à la main pour L-0053 :
    huit colonnes, sans nature, un refus y étant une ligne `hook`, tirée de la
    trace du socle."""
    lignes = chemin.read_text(encoding="utf-8").splitlines()
    if not lignes or not ENTETE.startswith(lignes[0]):
        raise Refus(f"{chemin} : ce n'est pas un extrait de cet outil")
    appels, refus = [], []
    for ligne in lignes[1:]:
        c = (ligne.split("\t") + [""] * 10)[:10]
        if c[0] == "modèle":
            outils = [o for o in re.split(r"(?<==ok) \| |(?<==erreur) \| |(?<=\+refus) \| ", c[7]) if o]
            appels.append({"heure": c[1], "sous_agent": "" if c[2] == "non" else c[2], "entree": int(c[3]),
                           "lu": int(c[4]), "ecrit": int(c[5]), "cinq": int(c[9] or 0), "sortie": int(c[6]),
                           "nature": c[8] or nature(outils)})
        elif c[0] == "refus" or c[7].startswith("Refus:"):
            etage, _, detail = c[7].removeprefix("Refus:").partition(":")
            if etage == "PreToolUse":
                outil, _, detail = detail.partition(":")
                etage = f"PreToolUse:{outil}"
            refus.append({"heure": c[1], "etage": etage, "detail": detail or "(détail non gardé)",
                          "origine": c[8] or "socle"})
    if not appels:
        raise Refus(f"{chemin} : aucun appel du modèle")
    return appels, refus


def transcriptions_locales():
    base = pathlib.Path(os.environ.get("CLAUDE_CONFIG_DIR") or pathlib.Path.home() / ".claude")
    dossier = base / "projects" / re.sub(r"[^A-Za-z0-9]", "-", str(RACINE))
    trouvees = sorted(dossier.glob("*.jsonl"))
    if not trouvees:
        raise Refus(f"aucune transcription dans {dossier}")
    return trouvees


def lire(chemin, trace):
    return lire_transcription(chemin, trace) if chemin.suffix == ".jsonl" else lire_extrait(chemin)


def points(lot, racine=RACINE):
    """Le titre d'un lot et ce qu'il a pris de chaque fenêtre, d'après les deux
    relevés que `socle start` et `socle close` ont notés."""
    fichiers = [*racine.glob(f"memory/backlog/{lot}-*.md"), *racine.glob(f"memory/backlog/closed/{lot}-*.md")]
    if len(fichiers) != 1:
        raise Refus(f"{lot} : {len(fichiers)} fichier(s) au backlog, un attendu")
    texte = fichiers[0].read_text(encoding="utf-8")
    titre = re.search(rf"^# {lot} — (.*)$", texte, re.M)
    releves = {}
    for bout in ("début", "fin"):
        vu = re.search(rf"utilisation-{bout} : ([^·\n]*)", texte)
        releves[bout] = re.findall(r"([\d.,]+) %(?: @ (\S+?))?(?=,|\s|$)", vu[1]) if vu else []
    lignes = []
    for i, fenetre in enumerate(("cinq heures", "semaine")):
        if any(len(releves[b]) != 2 for b in releves):
            lignes.append((fenetre, "inconnu : un relevé manque, au début ou à la fin"))
            continue
        (d, rd), (f, rf) = releves["début"][i], releves["fin"][i]
        if not rd or not rf:
            lignes.append((fenetre, f"{d} % → {f} %, sans remise à zéro notée : rien ne dit que c'est la même fenêtre"))
        elif abs(instant(rd) - instant(rf)) > datetime.timedelta(minutes=1):
            lignes.append((fenetre, f"illisible, deux fenêtres : {d} % (remise {rd}) puis {f} % (remise {rf})"))
        else:
            ecart = float(f.replace(",", ".")) - float(d.replace(",", "."))
            lignes.append((fenetre, f"{ecart:+g} points ({d} % → {f} %)"))
    return (titre[1] if titre else "?"), lignes


def nombre(n):
    return f"{n:,.0f}".replace(",", " ")


def part(a, b):
    return f"{100 * a / b:.1f} %".replace(".", ",") if b else "—"


def rapport(lot, sources, racine=RACINE):
    """Le rapport d'un lot ; `sources` : [(nom, appels, refus)]."""
    titre, fenetres = points(lot, racine)
    tous = [a for _, appels, _ in sources for a in appels]
    total = sum(map(cout, tous))
    s = [f"# {lot} — {titre}", ""]
    s += [f"- {fenetre} : {valeur}" for fenetre, valeur in fenetres]
    if any(DOUBLES[0] <= a["heure"][:10] <= DOUBLES[1] for a in tous):
        s.append(f"- **quotas doublés** du {DOUBLES[0]} au {DOUBLES[1]} (C-0025) : un point y vaut deux fois plus "
                 "de jetons ; ne pas le comparer à celui d'un lot hors de ces dates")
    s += ["", "| source | appels | dont sous-agents | jetons relus | coût pondéré | refus |", "|---|---:|---:|---:|---:|---:|"]
    for nom, appels, refus in [*sources, ("**ensemble**", tous, [r for x in sources for r in x[2]])]:
        s.append(f"| {nom} | {len(appels)} | {sum(bool(a['sous_agent']) for a in appels)} "
                 f"| {nombre(sum(a['lu'] + a['ecrit'] + a['entree'] for a in appels))} "
                 f"| {nombre(sum(map(cout, appels)))} | {len(refus)} |")
    for agent in sorted({a["sous_agent"] for a in tous if a["sous_agent"]}):
        siens = [a for a in tous if a["sous_agent"] == agent]
        s.append(f"\nSous-agent {agent} : {len(siens)} appels, {part(sum(map(cout, siens)), total)} du coût.")
    s += ["", "| nature de l'appel | conversation | sous-agents | part des appels | part du coût |", "|---|---:|---:|---:|---:|"]
    for n in [*(x for x, _ in NATURES), TRAVAIL, TEXTE]:
        eux = [a for a in tous if a["nature"] == n]
        sous = sum(bool(a["sous_agent"]) for a in eux)
        s.append(f"| {n} | {len(eux) - sous} | {sous} | {part(len(eux), len(tous))} | {part(sum(map(cout, eux)), total)} |")
    s.append("")
    refuses = {id(a) for _, appels, refus in sources for a in refuses_par_le_socle(appels, refus)}
    for nom, natures in (("Le socle, ses commandes, ses skills et les appels qu'il refuse", SOCLE),
                         ("Avec les outils de session et la mémoire", SOCLE + AUTOUR)):
        eux = [a for a in tous if a["nature"] in natures or id(a) in refuses]
        s.append(f"{nom} : {len(eux)} appels sur {len(tous)} ({part(len(eux), len(tous))}), "
                 f"{part(sum(map(cout, eux)), total)} du coût.")
    s.append(f"Appels refusés par le socle : {len(refuses)} sur {len(tous)} ({part(len(refuses), len(tous))}).")
    s += ["", "## Refus, chacun à classer : vraie prise, fausse alerte ou mise en forme", ""]
    n = 0
    for nom, _, refus in sources:
        for r in refus:
            n += 1
            s.append(f"{n}. {r['heure']} · {r['origine']} · {r['etage']} · {r['detail']} — {nom}")
    if not n:
        s.append("Aucun.")
    return "\n".join(s) + "\n"


def main(arguments):
    trace = RACINE / ".git" / "socle" / "hooks.log"
    try:
        if len(arguments) == 2 and arguments[0] == "extraire":
            appels, refus = [], []
            for t in transcriptions_locales():
                a, r = lire_transcription(t, trace)
                appels, refus = appels + a, refus + r
            pathlib.Path(arguments[1]).write_text(ecrire_extrait(appels, refus), encoding="utf-8")
            print(f"{arguments[1]} : {len(appels)} appels du modèle, {len(refus)} refus")
        elif len(arguments) >= 2 and arguments[0] == "mesurer":
            chemins = [pathlib.Path(a) for a in arguments[2:]] or transcriptions_locales()
            print(rapport(arguments[1], [(c.stem, *lire(c, trace)) for c in chemins]), end="")
        else:
            print(__doc__, file=sys.stderr)
            return 2
    except (Refus, OSError) as e:
        print(f"mesure-lot.py : {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
