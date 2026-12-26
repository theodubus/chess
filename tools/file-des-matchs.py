#!/usr/bin/env python3
"""La file des matchs, qui se lance seule depuis GitHub (B-0160).

  python3 tools/file-des-matchs.py verifier          # la file se lit-elle ? sans réseau
  python3 tools/file-des-matchs.py tour [--a-blanc]  # un tour : compter, puis lancer

Un tour lit `tools/file-des-matchs.toml`, compte les jobs en cours et lance les
suivants par `match.yml`, seize au plus sur le compte (D-0004).
`.github/workflows/file-des-matchs.yml` en fait un à chaque match fini, que
`match.yml` demande lui-même, et quatre par heure en filet.

**Rien ne se note d'un tour à l'autre : l'API de GitHub est le seul état.** Un job
déjà parti se reconnaît à son titre, que `match.yml` compose de ses entrées. D'où
le danger propre à cet outil : si ce titre changeait, plus aucun job ne serait
reconnu, et chaque tour relancerait la file entière. Trois défenses :
`tools/file-des-matchs-test.py` compose le titre depuis le `run-name` de
`match.yml` et le confronte à celui d'ici ; un tour attend de VOIR ce qu'il a
lancé, et ouvre sinon l'issue « arrêt général », qui retient les suivants tant
qu'elle est ouverte ; et si elle n'a pas pu s'ouvrir, un job de la file au titre
étranger, encore en cours, retient lui-même les tours d'après, qui la retentent.

**Ce qu'il ne fait jamais** : fusionner, rendre un verdict, imprimer un score.
Il calcule le premier regard d'ADR-0054 pour savoir s'il faut douze jobs de
plus, rien d'autre. Le verdict suit le skill `rendre-un-verdict`.
"""
import argparse
import dataclasses
import datetime
import json
import os
import pathlib
import re
import subprocess
import sys
import time
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
QUEUE = ROOT / "tools" / "file-des-matchs.toml"
POOL = ROOT / "tools" / "mettre-en-commun.sh"

MAX_JOBS = 16  # sur tout le compte, tous workflows lourds confondus (D-0004)
FIRST_LOOK, SECOND_LOOK = 12, 24  # les deux regards d'ADR-0054
EARLY_STOP = 6  # l'abandon d'ADR-0056, des seuls matchs qui le demandent
# Les workflows qui tiennent un runner longtemps. La CI n'en est pas : elle
# passe en quelques minutes, et la compter ferait taire la file à chaque push.
HEAVY = ("match", "classes", "force", "rejeu", "spsa", "mutation", "nnue-datagen", "nnue-train", "nnue-validation")
# Dans cet ordre : un run qui avance pendant qu'on lit est vu deux fois, jamais
# aucune. Les identifiants dédoublonnent.
PENDING = ("requested", "waiting", "pending", "queued", "in_progress")

ISSUE = "File des matchs : "
HALT = ISSUE + "arrêt général"

# Le temps laissé aux runs lancés pour apparaître dans la liste de l'API, en
# temps réel, et le pas entre deux lectures. Le jeton d'un workflow n'a que mille
# requêtes par heure : l'attente n'en prend qu'une centaine, et laisse de quoi
# ouvrir l'issue (revue de L-0081).
VISIBLE_WITHIN = 20 * 60
LOOK_EVERY = 30
# Un run qui change d'état pendant la lecture d'une liste la rend plus courte
# que le total qu'elle annonce : elle se relit avant de refuser (run 51781380016).
READS = 3
READ_AGAIN = 10
# Le temps laissé au match qui demande un tour pour finir lui-même.
CALLER_ENDS = 2 * 60
ESCAPES = "--allow-escape-sequences"
# Celui qui lance pour la file : le jeton du workflow.
ROBOT = "github-actions[bot]"


class Refusal(Exception):
    """La file ou l'API ne permet pas de décider : rien ne se lance."""


# --- La file ---------------------------------------------------------------


@dataclasses.dataclass(frozen=True)
class Match:
    nom: str
    candidat: str
    reference: str
    jobs: int
    regards: int
    cadence: str = "8+0.08"
    parties: int = 1400
    reglages: str = ""
    ignorer: tuple = ()
    abandon: bool = False

    @property
    def title(self):
        """Le titre que `match.yml` donne au run (son `run-name`)."""
        settings = f", réglages du candidat {self.reglages}" if self.reglages else ""
        return (
            f"Match {self.candidat} contre {self.reference} — {self.cadence}, {self.parties} parties, "
            f"graine auto, sonde non, ponder non, fils 1/1, x86-64-v3/x86-64-v3{settings}"
        )

    @property
    def inputs(self):
        """Les entrées de `match.yml`. Ce qui n'y est pas garde son défaut."""
        given = {
            "candidat": self.candidat,
            "reference": self.reference,
            "cadence": self.cadence,
            "parties": str(self.parties),
            "graine": "auto",
        }
        if self.reglages:
            given["reglages_candidat"] = self.reglages
        return given


@dataclasses.dataclass(frozen=True)
class Queue:
    depuis: datetime.date
    pause: bool
    matches: tuple
    places: int = MAX_JOBS
    # L'heure où `places` cesse de valoir : une campagne finit sans session
    # pour rendre ses places, et la file les reprend seule.
    jusqu_a: datetime.datetime | None = None

    def places_at(self, now):
        return MAX_JOBS if self.jusqu_a and now >= self.jusqu_a else self.places


# Un titre que la file a pu composer, même pour un match retiré depuis.
OWN_TITLE = re.compile(
    r"Match [0-9a-f]{40} contre [0-9a-f]{40} — [\d/+.]+, \d+ parties, graine auto, sonde non, ponder non, "
    r"fils 1/1, x86-64-v3/x86-64-v3(, réglages du candidat SR_.+)?"
)

SHAPES = {
    "nom": r"[\w' .,()+-]{1,60}",
    "candidat": r"[0-9a-f]{40}",
    "reference": r"[0-9a-f]{40}",
    "cadence": r"\d+/\d+(\+\d+(\.\d+)?)?|\d+\+\d+(\.\d+)?",
    "reglages": r"SR_[A-Z][A-Z0-9_]*=-?\d+( SR_[A-Z][A-Z0-9_]*=-?\d+)*",
}


def read_match(raw, rank):
    where = f"match n° {rank}" + (f" ({raw['nom']})" if isinstance(raw.get("nom"), str) else "")
    known = {f.name for f in dataclasses.fields(Match)}
    if unknown := sorted(set(raw) - known):
        raise Refusal(f"{where} : clé inconnue : {', '.join(unknown)}")
    for key in ("nom", "candidat", "reference"):
        if key not in raw:
            raise Refusal(f"{where} : « {key} » manque")
    for key, shape in SHAPES.items():
        if key in raw and not (isinstance(raw[key], str) and re.fullmatch(shape, raw[key])):
            raise Refusal(f"{where} : « {key} » illisible : {raw[key]!r}")
    for key in ("jobs", "regards", "parties"):
        # `type` et non `isinstance` : en Python, un booléen est un entier.
        if key in raw and type(raw[key]) is not int:
            raise Refusal(f"{where} : « {key} » n'est pas un entier : {raw[key]!r}")

    looks = raw.get("regards", 1)
    if looks not in (1, 2):
        raise Refusal(f"{where} : un match se lit en un regard ou en deux, jamais {looks} (ADR-0054)")
    if looks == 2 and "jobs" in raw:
        raise Refusal(f"{where} : en deux regards, le nombre de jobs est celui d'ADR-0054 ; retirer « jobs »")
    if looks == 1 and "jobs" not in raw:
        raise Refusal(f"{where} : « jobs » manque, ou « regards = 2 »")
    jobs = raw.get("jobs", FIRST_LOOK)
    if not 1 <= jobs <= SECOND_LOOK:
        raise Refusal(f"{where} : {jobs} jobs, attendu de 1 à {SECOND_LOOK}")
    early = raw.get("abandon", False)
    if type(early) is not bool:
        raise Refusal(f"{where} : « abandon » attend true ou false")
    if early and looks != 2:
        raise Refusal(f"{where} : « abandon » ne vaut qu'en deux regards (ADR-0056)")
    games = raw.get("parties", 1400)
    if not (2 <= games <= 5000 and games % 2 == 0):
        raise Refusal(f"{where} : {games} parties par job, attendu un nombre pair de 2 à 5 000")
    if raw["candidat"] == raw["reference"] and not raw.get("reglages"):
        raise Refusal(f"{where} : le même commit des deux côtés, sans réglage qui les sépare")
    skipped = raw.get("ignorer", [])
    if not (isinstance(skipped, list) and all(type(i) is int for i in skipped)):
        raise Refusal(f"{where} : « ignorer » attend une liste d'identifiants de runs")
    return Match(**{**raw, "jobs": jobs, "regards": looks, "ignorer": tuple(skipped)})


def read_queue(text):
    try:
        raw = tomllib.loads(text)
    except tomllib.TOMLDecodeError as e:
        raise Refusal(f"la file n'est pas du TOML : {e}") from e
    if unknown := sorted(set(raw) - {"depuis", "pause", "places", "places_jusqu_a", "match"}):
        raise Refusal(f"clé inconnue en tête de file : {', '.join(unknown)}")
    since = raw.get("depuis")
    # Un `datetime` est aussi une `date` : `type`, encore.
    if type(since) is not datetime.date:
        raise Refusal("« depuis » attend une date, par exemple 2026-12-25")
    pause = raw.get("pause", False)
    if type(pause) is not bool:
        raise Refusal("« pause » attend true ou false")
    places = raw.get("places", MAX_JOBS)
    if type(places) is not int or not 0 <= places <= MAX_JOBS:
        raise Refusal(f"« places » attend un entier de 0 à {MAX_JOBS}")
    until = raw.get("places_jusqu_a")
    if until is not None and (type(until) is not datetime.datetime or until.tzinfo is None):
        raise Refusal("« places_jusqu_a » attend une date et une heure avec son fuseau, par exemple 2026-12-27T09:30:00Z")
    if until is not None and "places" not in raw:
        raise Refusal("« places_jusqu_a » sans « places » : il n'y a rien à faire cesser")
    matches = tuple(read_match(m, i) for i, m in enumerate(raw.get("match", []), 1))
    # Deux matchs au même titre se partageraient les mêmes jobs sans le savoir.
    seen = {}
    for m in matches:
        if m.title in seen:
            raise Refusal(f"« {m.nom} » et « {seen[m.title]} » sont le même match : leurs jobs ne se distingueraient pas")
        seen[m.title] = m.nom
    return Queue(since, pause, matches, places, until)


# --- Ce que GitHub dit -----------------------------------------------------


@dataclasses.dataclass(frozen=True)
class Run:
    id: int
    title: str
    status: str
    conclusion: str | None
    author: str = ""

    @property
    def done(self):
        return self.status == "completed"


def read_log(log):
    """Le vecteur et les anomalies d'un journal de job, ou `None` s'il n'en porte pas.

    Le résumé est le dernier bloc du job, et son titre paraît deux fois : dans le
    script que GitHub recopie, puis dans sa sortie. C'est la dernière qui compte.
    """
    text = re.sub(r"(?m)^\S+Z ", "", log)
    start = text.rfind("## Match — ")
    if start < 0:
        return None
    text = text[start:]
    vectors = re.findall(r"Ptnml\(0-2\): \[(\d+(?:, *\d+){4})\]", text)
    counted = re.search(r"\*\*(\d+) ANOMALIE", text)
    if not vectors or not (counted or "Aucune perte au temps" in text):
        return None
    return {"ptnml": vectors[-1].replace(" ", ""), "anomalies": int(counted.group(1)) if counted else 0}


class GitHub:
    """L'API, par `gh`. Une lecture incomplète lève : compter trop peu ferait lancer trop."""

    def __init__(self, repo, cache=None):
        self.base = f"repos/{repo}"
        self.repo = repo
        self.sleep = time.sleep
        self.cache_path = pathlib.Path(cache) if cache else None
        self.cache = {}
        if self.cache_path and self.cache_path.exists() and (text := self.cache_path.read_text()):
            self.cache = json.loads(text)

    def call(self, path, body=None, raw=False):
        command = ["gh", "api", f"{self.base}/{path}"]
        if body is not None:
            command += ["-X", "POST", "--input", "-"]
        given = json.dumps(body) if body is not None else None
        p = subprocess.run(command, input=given, capture_output=True, text=True)
        # Un journal de job porte des séquences de terminal. Le `gh` des runners
        # refuse de les rendre sans cette option, que d'autres versions ne
        # connaissent pas : elle ne se donne qu'à celle qui la demande.
        if raw and p.returncode and ESCAPES in p.stderr:
            p = subprocess.run([*command, ESCAPES], input=given, capture_output=True, text=True)
        if p.returncode:
            raise Refusal(f"API GitHub, {path.split('?')[0]} : {p.stderr.strip()[:200]}")
        if raw:
            return p.stdout
        return json.loads(p.stdout) if p.stdout.strip() else None

    def pages(self, path, key):
        """Toutes les pages d'une liste, comptées contre le total qu'elle annonce."""
        for left in range(READS - 1, -1, -1):
            found, page = {}, 1
            while True:
                answer = self.call(f"{path}{'&' if '?' in path else '?'}per_page=100&page={page}")
                found.update({item["id"]: item for item in answer[key]})
                if len(answer[key]) < 100:
                    break
                page += 1
            if len(found) >= answer["total_count"]:
                return list(found.values())
            if left:
                self.sleep(READ_AGAIN)
        raise Refusal(f"{path} : {len(found)} éléments lus sur {answer['total_count']} annoncés")

    def ended(self, run):
        return self.call(f"actions/runs/{run}")["status"] == "completed"

    def busy(self):
        """Les jobs qui tiennent ou attendent un runner, hors CI."""
        runs = {}
        for status in PENDING:
            for r in self.pages(f"actions/runs?status={status}", "workflow_runs"):
                runs[r["id"]] = pathlib.PurePath(r["path"].split("@")[0]).stem
        total = 0
        for run, workflow in runs.items():
            if workflow not in HEAVY:
                continue
            if workflow == "match":
                total += 1
                continue
            # Un balayage de mutation tient treize jobs, une manche SPSA huit.
            jobs = self.pages(f"actions/runs/{run}/jobs", "jobs")
            total += max(1, sum(j["status"] != "completed" for j in jobs))
        return total

    def match_runs(self, since, today):
        """Les runs de `match.yml` lancés sur `main`, du plus ancien au plus récent.

        Jour par jour : l'API ne rend que mille résultats par recherche, et des
        jobs sortis de la fenêtre se relanceraient.
        """
        found, day = [], since
        while day <= today:
            window = f"{day}T00:00:00Z..{day}T23:59:59Z"
            found += self.pages(f"actions/workflows/match.yml/runs?branch=main&created={window}", "workflow_runs")
            day += datetime.timedelta(days=1)
        runs = {r["id"]: Run(r["id"], r["display_title"], r["status"], r["conclusion"], r["actor"]["login"]) for r in found}
        return [runs[i] for i in sorted(runs)]

    def result(self, run):
        """`read_log` du job, gardé d'un tour à l'autre ; lève si l'API ne le sert pas."""
        key = str(run.id)
        if key not in self.cache:
            jobs = self.pages(f"actions/runs/{run.id}/jobs", "jobs")
            # Par son nom : le run porte aussi le job qui relance la file.
            played = next((j for j in jobs if j["name"] == "Match"), None)
            if played is None:
                raise Refusal(f"le run {run.id} n'a pas de job « Match »")
            self.cache[key] = read_log(self.call(f"actions/jobs/{played['id']}/logs", raw=True))
            if self.cache_path:
                self.cache_path.write_text(json.dumps(self.cache))
        return self.cache[key]

    def launch(self, match):
        self.call("actions/workflows/match.yml/dispatches", {"ref": "main", "inputs": match.inputs})

    def issues(self, since):
        """Les issues de la file, et si elles sont ouvertes. De mains sûres
        seulement : le dépôt est public, n'importe qui peut en ouvrir une."""
        found = []
        # Les ouvertes, sans borne de date : un arrêt général plus vieux que la
        # file retient encore.
        for wanted in ("state=open", f"state=all&since={since}T00:00:00Z"):
            page = 1
            while True:
                answer = self.call(f"issues?{wanted}&per_page=100&page={page}")
                found += answer
                if len(answer) < 100:
                    break
                page += 1
        titles = {}
        for i in found:
            safe = i["author_association"] in ("OWNER", "MEMBER", "COLLABORATOR") or i["user"]["type"] == "Bot"
            if safe and i["title"].startswith(ISSUE):
                titles[i["title"]] = titles.get(i["title"], False) or i["state"] == "open"
        return titles

    def open_issue(self, title, body):
        self.call("issues", {"title": title, "body": body})


# --- La décision -----------------------------------------------------------


def look(vectors):
    """Ce que le premier regard d'ADR-0054 demande : `prolonger`, `clos` ou `douteux`."""
    p = subprocess.run([str(POOL), "--regard", "1", *vectors], capture_output=True, text=True)
    decision = re.search(r"(?m)^REGARD 1 .* : (.*)$", p.stdout)
    # Code 2, des jobs qui se contredisent : un groupe sur neuf dans les faits
    # (F-0022), et le regard y décide quand même. Tout autre code, dont deux
    # jobs identiques, est une donnée douteuse.
    if p.returncode not in (0, 2) or not decision:
        return "douteux"
    return "prolonger" if decision.group(1).startswith("A PROLONGER") else "clos"


def hopeless(vectors):
    """L'abandon d'ADR-0056, à six jobs : `abandonner`, `poursuivre` ou `douteux`."""
    p = subprocess.run([str(POOL), "--abandon", *vectors], capture_output=True, text=True)
    decision = re.search(r"(?m)^ABANDON .* : (.*)$", p.stdout)
    if p.returncode not in (0, 2) or not decision:
        return "douteux"
    return "poursuivre" if decision.group(1).startswith("A POURSUIVRE") else "abandonner"


@dataclasses.dataclass
class State:
    match: Match
    runs: list
    target: int
    extended: bool = False
    stop: str = ""  # pourquoi ce match ne lance plus rien, et ne repart pas seul
    culprit: int = 0  # le run en cause : il donne son nom à l'issue
    wait: str = ""  # pourquoi il ne lance rien à ce tour

    @property
    def missing(self):
        return 0 if self.stop or self.wait else max(0, self.target - len(self.runs))

    @property
    def issue(self):
        return f"{ISSUE}{self.match.nom} arrêté, run {self.culprit}"


def examine(match, runs, result):
    mine = [r for r in runs if r.title == match.title and r.id not in match.ignorer]
    state = State(match, mine, match.jobs)

    def stopped(run, why):
        state.stop, state.culprit = why, run.id
        return state

    results = {}
    for run in (r for r in mine if r.done):
        # Tout ce qui n'est pas un succès arrête : un job coupé par son plafond se
        # dit « cancelled », et le relancer le ferait mourir sans fin au même endroit.
        if run.conclusion != "success":
            return stopped(run, f"un job a fini en « {run.conclusion} »")
        try:
            results[run.id] = result(run)
        except Refusal as e:
            state.wait = f"le journal du run {run.id} ne se lit pas : {e}"
            return state
        if results[run.id] is None:
            return stopped(run, "un journal ne porte pas de résultat")
        if n := results[run.id]["anomalies"]:
            return stopped(run, f"{n} perte(s) au temps, coup(s) illégal(aux) ou moteur(s) perdu(s) dans un job")

    # Six jobs d'abord, pour un match qui demande l'abandon (ADR-0056). Un match
    # déjà lancé plus loin a passé ce point : ses jobs sont payés.
    if match.abandon and len(mine) <= EARLY_STOP:
        state.target = EARLY_STOP
        if len(mine) == EARLY_STOP and all(r.done for r in mine):
            answer = hopeless([results[r.id]["ptnml"] for r in mine])
            if answer == "douteux":
                return stopped(mine[-1], "l'abandon ne se calcule pas sur les six premiers jobs")
            if answer == "poursuivre":
                state.target = match.jobs
        return state

    # Le premier regard, sur les douze premiers lancés, tous finis.
    first = mine[:FIRST_LOOK]
    if match.regards == 2 and len(first) == FIRST_LOOK and all(r.done for r in first):
        answer = look([results[r.id]["ptnml"] for r in first])
        if answer == "douteux":
            return stopped(first[-1], "le premier regard ne se calcule pas sur les douze premiers jobs")
        if answer == "prolonger":
            state.target, state.extended = SECOND_LOOK, True
    return state


def plan(states, busy, places=MAX_JOBS):
    """Les matchs à lancer, un par job, dans l'ordre : les prolongés d'abord (ADR-0054).

    `places` borne les jobs de la file elle-même : entre deux manches, une
    campagne SPSA n'a aucun job en cours, et la file prendrait les siens."""
    ordered = sorted(states, key=lambda s: not s.extended)
    wanted = [s.match for s in ordered for _ in range(s.missing)]
    own = sum(not r.done for s in states for r in s.runs)
    return wanted[: max(0, min(MAX_JOBS - busy, places - own))]


# --- Le tour ---------------------------------------------------------------


def describe(state):
    if state.stop:
        return f"ARRÊTÉ — {state.stop} (run {state.culprit})"
    if state.wait:
        return f"en attente — {state.wait}"
    if state.missing:
        return f"{state.missing} job(s) à lancer"
    if all(r.done for r in state.runs):
        return "fini : le verdict revient à une session"
    return "tous lancés"


def tell(state, repo):
    link = f"https://github.com/{repo}"
    return (
        f"La file des matchs ne lance plus rien pour « {state.match.nom} » : {state.stop}, "
        f"[run {state.culprit}]({link}/actions/runs/{state.culprit}).\n\n"
        f"- candidat : `{state.match.candidat}`\n- référence : `{state.match.reference}`\n\n"
        f"Les autres matchs continuent. Pour le reprendre, une session écarte ce run par `ignorer`, "
        f"avec sa raison, ou retire le match, dans `tools/file-des-matchs.toml`. "
        f"Fermer cette issue ne le relance pas."
    )


def halt(hub, why, sleep, say):
    """Ouvre l'arrêt général. Un refus se retente : sans l'issue, le tour suivant relance."""
    body = (
        f"{why}\n\n**Rien ne se lance tant que cette issue est ouverte.** "
        f"La fermer fait repartir la file, une fois la cause vue."
    )
    for left in range(4, -1, -1):
        try:
            return hub.open_issue(HALT, body)
        except Refusal as e:
            say(f"l'issue d'arrêt n'a pas pu s'ouvrir, {left} essai(s) encore : {e}")
            if not left:
                raise
            sleep(60)


def turn(queue, hub, today, dry=False, sleep=time.sleep, say=print, clock=time.monotonic, caller=None, now=None):
    """Un tour. Rend 0, ou 1 si la file s'est arrêtée d'elle-même."""
    # Le match qui demande ce tour le fait de son dernier job : compté encore en
    # cours, il garderait sa place, et son résultat attendrait le match d'après.
    until = clock() + CALLER_ENDS
    while caller and not hub.ended(caller) and clock() < until:
        sleep(5)

    issues = hub.issues(queue.depuis)
    runs = hub.match_runs(queue.depuis, today)
    states = [examine(m, runs, hub.result) for m in queue.matches]
    # Après la liste des runs : un job parti entre les deux compte au moins ici.
    busy = hub.busy()

    say("| match | finis | lancés | visés | état |")
    say("|---|---|---|---|---|")
    for s in states:
        say(f"| {s.match.nom} | {sum(r.done for r in s.runs)} | {len(s.runs)} | {s.target} | {describe(s)} |")
    say("")

    for s in states:
        if s.stop and s.issue not in issues:
            say(f"issue à ouvrir : {s.issue}")
            if not dry:
                hub.open_issue(s.issue, tell(s, hub.repo))

    now = now or datetime.datetime.now(datetime.timezone.utc)
    launches = plan(states, busy, queue.places_at(now))
    if issues.get(HALT):
        say(f"{busy} job(s) en cours. L'issue « {HALT} » est ouverte : rien ne se lance tant qu'elle l'est.")
        return 0
    # Un job que la file a lancé et ne sait pas lire : le tour qui l'a lancé n'a
    # pas pu ouvrir l'arrêt général, ou a été coupé avant.
    if strange := [r for r in runs if r.author == ROBOT and not r.done and not OWN_TITLE.fullmatch(r.title)]:
        say(f"{len(strange)} job(s) en cours au titre étranger, dont le run {strange[0].id} : rien ne se lance.")
        if not dry:
            halt(
                hub,
                f"Des jobs lancés par la file portent un titre qu'elle ne reconnaît pas, dont le run "
                f"{strange[0].id}, « {strange[0].title[:200]} ». Le `run-name` de `match.yml` a dû changer.",
                sleep,
                say,
            )
        return 1
    if queue.pause:
        say(f"{busy} job(s) en cours. La file est en pause : rien ne se lance.")
        return 0
    say(f"{busy} job(s) en cours sur {MAX_JOBS}, {len(launches)} à lancer.")
    if dry:
        for m in launches:
            say(f"lancerait : {m.nom}")
        return 0

    before = {r.id for r in runs}
    launched, failure = [], None
    for m in launches:
        try:
            hub.launch(m)
        except Refusal as e:
            # Pas de sortie ici : ceux d'avant doivent être vus, plus bas.
            failure = e
            say(f"pas lancé : {m.nom} — {e}")
            break
        launched.append(m)
        say(f"lancé : {m.nom}")
        sleep(2)
    if not launched:
        return 1 if failure else 0

    # Rendre la main avant de voir ces jobs les ferait relancer au tour suivant.
    # Seuls les runs du jour se relisent : toute la fenêtre, une requête par jour,
    # épuiserait en dix jours le quota qu'il faut pour ouvrir l'issue.
    until = clock() + VISIBLE_WITHIN
    while True:
        try:
            fresh = [r.title for r in hub.match_runs(today, today + datetime.timedelta(days=1)) if r.id not in before]
        except Refusal:
            fresh = []
        lost = sorted({m.nom for m in launched if fresh.count(m.title) < launched.count(m)})
        if not lost:
            say(f"{len(launched)} job(s) lancé(s), tous vus.")
            return 1 if failure else 0
        if clock() >= until:
            break
        sleep(LOOK_EVERY)
    say(f"des jobs lancés ne se retrouvent pas : {', '.join(lost)}")
    halt(
        hub,
        f"La file a lancé des jobs qu'elle ne retrouve pas au bout de {VISIBLE_WITHIN // 60} minutes : "
        f"{', '.join(lost)}. Soit GitHub tarde, soit le titre des runs de `match.yml` a changé ; au tour "
        f"suivant, elle les relancerait.",
        sleep,
        say,
    )
    return 1


def main():
    parser = argparse.ArgumentParser(description="La file des matchs, qui se lance seule depuis GitHub.")
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("verifier", help="lire la file, sans réseau")
    one = commands.add_parser("tour", help="compter les jobs en cours, puis lancer les suivants")
    one.add_argument("--a-blanc", action="store_true", help="dire ce qui se ferait, sans rien lancer ni ouvrir")
    one.add_argument("--cache", help="un fichier JSON où garder les résultats déjà lus")
    one.add_argument("--demande-par", type=int, metavar="RUN", help="le match qui finit et demande ce tour, attendu d'abord")
    args = parser.parse_args()
    try:
        queue = read_queue(QUEUE.read_text())
        if args.command == "verifier":
            print(f"la file se lit : {len(queue.matches)} match(s){', en pause' if queue.pause else ''}")
            return 0
        hub = GitHub(os.environ.get("GITHUB_REPOSITORY", "theodubus/chess"), args.cache)
        today = datetime.datetime.now(datetime.timezone.utc).date()
        return turn(queue, hub, today, dry=args.a_blanc, caller=args.demande_par)
    except Refusal as e:
        print(f"REFUS : {e}. Rien n'est lancé de plus.", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
