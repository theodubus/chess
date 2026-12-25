"""Éprouve tools/file-des-matchs.py sur des GitHub fabriqués.

Tourne dans `tools/verify.sh` et dans la CI. L'outil lance des jobs sans que
personne regarde : ses fautes possibles sont d'en lancer trop, deux fois les
mêmes, ou de continuer un match douteux. Chaque cas en fabrique une.
"""
import datetime
import importlib.util
import json
import pathlib
import re
import subprocess
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("file_des_matchs", HERE / "file-des-matchs.py")
fm = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fm)

DAY = datetime.date(2026, 12, 25)
A, B, C, D = ("a" * 40, "b" * 40, "c" * 40, "d" * 40)

# Des vecteurs dont `tools/mettre-en-commun.sh --regard 1` rend chaque décision,
# douze jobs variés d'une paire pour ne pas être refusés comme des copies.
def twelve(low, high):
    return [f"5,{low + i % 6},462,{high - i % 6},{6 + i % 5}" for i in range(12)]


ABANDONED = twelve(112, 112)
EXTENDED = twelve(107, 117)
ADOPTED = twelve(95, 129)
CONTRADICTORY = twelve(107, 117)[:10] + ["5,60,462,164,9", "9,164,462,60,5"]
REPEATED = twelve(107, 117)[:11] + twelve(107, 117)[:1]


def queue(*matches, pause=False, since="2026-12-24"):
    text = f"depuis = {since}\npause = {str(pause).lower()}\n"
    for m in matches:
        text += "\n[[match]]\n" + "".join(f"{k} = {json.dumps(v)}\n" for k, v in m.items())
    return fm.read_queue(text)


def two_looks(nom="deux temps", candidat=A, reference=B, **more):
    return {"nom": nom, "candidat": candidat, "reference": reference, "regards": 2, **more}


def one_look(nom="un temps", candidat=C, reference=D, jobs=4, **more):
    return {"nom": nom, "candidat": candidat, "reference": reference, "jobs": jobs, **more}


class FakeHub:
    """Un GitHub en mémoire : ce qu'on lance y paraît, sauf si on lui dit de se taire."""

    repo = "theo/essai"

    def __init__(self, other_jobs=0, blind=False, refuse_after=None, title=lambda t: t):
        self.runs, self.results, self.known, self.opened, self.launched = [], {}, {}, [], []
        self.other_jobs, self.blind, self.refuse_after, self.title = other_jobs, blind, refuse_after, title

    def add(self, match, vectors=(), conclusion="success", anomalies=0, running=0):
        for v in vectors:
            run = fm.Run(len(self.runs) + 1, match.title, "completed", conclusion)
            self.runs.append(run)
            self.results[run.id] = {"ptnml": v, "anomalies": anomalies}
        for _ in range(running):
            self.runs.append(fm.Run(len(self.runs) + 1, match.title, "in_progress", None))
        return self

    def match_runs(self, since, today):
        return list(self.runs)

    def result(self, run):
        answer = self.results[run.id]
        if isinstance(answer, Exception):
            raise answer
        return answer

    def busy(self):
        return self.other_jobs + sum(not r.done for r in self.runs)

    def issues(self, since):
        return dict(self.known)

    def open_issue(self, title, body):
        self.opened.append(title)
        self.known[title] = True

    def launch(self, match):
        if self.refuse_after is not None and len(self.launched) >= self.refuse_after:
            raise fm.Refusal("502")
        self.launched.append(match.nom)
        if not self.blind:
            self.runs.append(fm.Run(len(self.runs) + 1, self.title(match.title), "queued", None))


def turn(q, hub, **more):
    said = []
    code = fm.turn(q, hub, DAY, sleep=lambda s: None, say=said.append, **more)
    return code, "\n".join(said)


class TheQueue(unittest.TestCase):
    def refuses(self, why, *matches, **more):
        with self.assertRaisesRegex(fm.Refusal, why):
            queue(*matches, **more)

    def test_the_real_one_reads(self):
        fm.read_queue(fm.QUEUE.read_text())

    def test_what_it_refuses(self):
        self.refuses("candidat", one_look(candidat="abc123"))
        self.refuses("reference", one_look(reference="main"))
        self.refuses("cadence", one_look(cadence="8+0.08; rm -rf"))
        self.refuses("reglages", one_look(reglages="SR_X=1 $(id)"))
        self.refuses("reglages", one_look(reglages="PATH=1"))
        self.refuses("clé inconnue", one_look(livre="tools/book.epd"))
        self.refuses("« nom » manque", {"candidat": A, "reference": B, "jobs": 4})
        self.refuses("nombre pair", one_look(parties=0))
        self.refuses("nombre pair", one_look(parties=1399))
        self.refuses("25 jobs", one_look(jobs=25))
        self.refuses("0 jobs", one_look(jobs=0))
        self.refuses("pas un entier", one_look(jobs=True))
        self.refuses("« jobs » manque", {"nom": "x", "candidat": A, "reference": B})
        self.refuses("retirer « jobs »", two_looks(jobs=12))
        self.refuses("jamais 3", {**two_looks(), "regards": 3})
        self.refuses("le même commit", one_look(candidat=D))
        self.refuses("le même match", one_look(), one_look(nom="un autre"))
        self.refuses("ignorer", one_look(ignorer=["12"]))
        self.refuses("depuis", since='"hier"')

    def test_the_same_commit_with_a_setting_passes(self):
        q = queue(one_look(candidat=D, reglages="SR_X=1 SR_Y=-2"), one_look(candidat=D, reglages="SR_X=2"))
        self.assertEqual(len(q.matches), 2)


class TheTitle(unittest.TestCase):
    """Un titre que `match.yml` ne donnerait pas ferait relancer la file sans fin."""

    @staticmethod
    def rendered(inputs):
        """Le `run-name` de match.yml, ses expressions remplacées par leur valeur."""
        text = (fm.ROOT / ".github/workflows/match.yml").read_text()
        block = re.search(r"(?m)^run-name: >-\n((?:  .*\n)+)", text).group(1)
        template = " ".join(line.strip() for line in block.splitlines())
        defaults = dict(re.findall(r'(?m)^      (\w+):\n        description: .*\n        required: .*\n        default: "(.*)"$', text))
        values = {**defaults, **inputs}

        def value(expression):
            expression = expression.strip()
            if m := re.fullmatch(r"inputs\.(\w+)", expression):
                return values[m[1]]
            if m := re.fullmatch(r"inputs\.(\w+)(?: (==|!=) '([^']*)')? && (.+) \|\| ''", expression):
                given = values[m[1]]
                holds = bool(given) if m[2] is None else (given == m[3]) == (m[2] == "==")
                return value(m[4]) if holds else ""
            if m := re.fullmatch(r"format\('([^']*)', inputs\.(\w+)\)", expression):
                return m[1].replace("{0}", values[m[2]])
            if m := re.fullmatch(r"'([^']*)'", expression):
                return m[1]
            raise AssertionError(f"expression du run-name que ce test ne sait pas lire : {expression}")

        return re.sub(r"\$\{\{(.*?)\}\}", lambda m: value(m[1]), template)

    def test_it_is_the_one_match_yml_gives(self):
        for m in queue(
            two_looks(),
            one_look(cadence="60+0.6", parties=330),
            one_look(cadence="12+0", candidat=D, reglages="SR_X=1 SR_Y=-2"),
        ).matches:
            self.assertEqual(m.title, self.rendered(m.inputs))

    def test_a_real_one(self):
        # Copié de la liste des runs, le 25 déc. 2026 (run 51716889253).
        real = (
            "Match 3f77e63435ea1a34e1c2f8bdb0462f5ca0295067 contre fe6c50f8837281aba96863be96af4a56e2a8181e — 8+0.08, "
            "1400 parties, graine auto, sonde non, ponder non, fils 1/1, x86-64-v3/x86-64-v3"
        )
        (m,) = queue(
            two_looks(
                candidat="3f77e63435ea1a34e1c2f8bdb0462f5ca0295067",
                reference="fe6c50f8837281aba96863be96af4a56e2a8181e",
            )
        ).matches
        self.assertEqual(m.title, real)


class TheTurn(unittest.TestCase):
    def test_sixteen_at_most_in_the_order_of_the_file(self):
        q, hub = queue(one_look(), two_looks(), one_look(nom="après", candidat=B)), FakeHub(other_jobs=3)
        code, _ = turn(q, hub)
        self.assertEqual(code, 0)
        self.assertEqual(hub.launched, ["un temps"] * 4 + ["deux temps"] * 9)
        self.assertEqual(hub.busy(), 16)

    def test_no_place_no_launch_even_past_sixteen(self):
        for other in (16, 20):
            hub = FakeHub(other_jobs=other)
            turn(queue(one_look()), hub)
            self.assertEqual(hub.launched, [])

    def test_a_second_turn_launches_nothing_twice(self):
        q, hub = queue(one_look(), one_look(nom="après", candidat=B)), FakeHub()
        turn(q, hub)
        turn(q, hub)
        self.assertEqual(sorted(hub.launched), ["après"] * 4 + ["un temps"] * 4)

    def test_what_a_session_launched_counts(self):
        q = queue(one_look())
        hub = FakeHub().add(q.matches[0], ["5,110,462,112,8"], running=2)
        turn(q, hub)
        self.assertEqual(len(hub.launched), 1)

    def test_two_settings_of_one_commit_are_two_matches(self):
        q = queue(*(one_look(nom=f"x{i}", candidat=D, reglages=f"SR_X={i}") for i in (1, 12)))
        hub = FakeHub().add(q.matches[1], running=4)
        turn(q, hub)
        self.assertEqual(hub.launched, ["x1"] * 4)

    def test_pause(self):
        hub = FakeHub()
        _, said = turn(queue(one_look(), pause=True), hub)
        self.assertEqual(hub.launched, [])
        self.assertIn("en pause", said)

    def test_a_dry_turn_does_nothing(self):
        q = queue(one_look(), two_looks())
        hub = FakeHub().add(q.matches[0], ["5,110,462,112,8"], conclusion="failure")
        _, said = turn(q, hub, dry=True)
        self.assertEqual((hub.launched, hub.opened), ([], []))
        self.assertEqual(said.count("lancerait : deux temps"), 12)


class TheTwoLooks(unittest.TestCase):
    def after(self, vectors, **more):
        q = queue(one_look(jobs=3), two_looks())
        hub = FakeHub().add(q.matches[1], vectors, **more)
        code, said = turn(q, hub)
        return hub, said

    def test_twelve_more_first_in_the_queue(self):
        hub, _ = self.after(EXTENDED)
        self.assertEqual(hub.launched, ["deux temps"] * 12 + ["un temps"] * 3)

    def test_a_settled_match_stays_at_twelve(self):
        for vectors in (ADOPTED, ABANDONED):
            hub, said = self.after(vectors)
            self.assertEqual(hub.launched, ["un temps"] * 3)
            self.assertIn("le verdict revient à une session", said)

    def test_not_before_the_twelve_are_done(self):
        hub, _ = self.after(EXTENDED[:11], running=1)
        self.assertEqual(hub.launched, ["un temps"] * 3)

    def test_never_a_third_look(self):
        hub, _ = self.after(EXTENDED + EXTENDED)
        self.assertEqual(hub.launched, ["un temps"] * 3)

    def test_the_first_twelve_decide_alone(self):
        # Les suivants, même mauvais, ne défont pas une prolongation commencée.
        hub, _ = self.after(EXTENDED + ABANDONED[:3])
        self.assertEqual(hub.launched.count("deux temps"), 9)

    def test_contradictory_jobs_are_extended_like_the_others(self):
        # Le code 2 de l'outil : sans ce cas, rien ne dirait qu'il l'a rendu.
        said = subprocess.run([str(fm.POOL), "--regard", "1", *CONTRADICTORY], capture_output=True, text=True)
        self.assertEqual(said.returncode, 2, said.stdout)
        hub, _ = self.after(CONTRADICTORY)
        self.assertEqual(hub.launched[:12], ["deux temps"] * 12)

    def test_a_repeated_job_stops_the_match(self):
        hub, _ = self.after(REPEATED)
        self.assertEqual(hub.launched, ["un temps"] * 3)
        self.assertEqual(hub.opened, ["File des matchs : deux temps arrêté, run 12"])

    def test_no_score_is_told(self):
        for vectors in (EXTENDED, ADOPTED, ABANDONED):
            _, said = self.after(vectors)
            self.assertNotRegex(said, r"Elo|ADOPT|ABANDON|[+-]\d")


class TheStops(unittest.TestCase):
    def stopped(self, **more):
        q = queue(two_looks(), one_look())
        hub = FakeHub().add(q.matches[0], ["5,110,462,112,8"], **more)
        turn(q, hub)
        self.assertEqual(hub.launched, ["un temps"] * 4, "les autres matchs continuent")
        self.assertEqual(hub.opened, ["File des matchs : deux temps arrêté, run 1"])
        turn(q, hub)
        self.assertEqual(len(hub.opened), 1, "une seule issue par arrêt")
        return q, hub

    def test_a_failed_job(self):
        self.stopped(conclusion="failure")

    def test_a_job_cut_by_its_ceiling(self):
        # Relancé, il mourrait sans fin au même endroit.
        self.stopped(conclusion="cancelled")

    def test_a_loss_on_time(self):
        self.stopped(anomalies=1)

    def test_a_closed_issue_does_not_come_back(self):
        q, hub = self.stopped(anomalies=1)
        hub.known[hub.opened[0]] = False
        turn(q, hub)
        self.assertEqual(len(hub.opened), 1)
        self.assertNotIn("deux temps", hub.launched)

    def test_a_log_without_a_result(self):
        q = queue(two_looks())
        hub = FakeHub().add(q.matches[0], ["x"])
        hub.results[1] = None
        turn(q, hub)
        self.assertEqual((hub.launched, len(hub.opened)), ([], 1))

    def test_a_log_out_of_reach_waits_without_an_issue(self):
        q = queue(two_looks(), one_look())
        hub = FakeHub().add(q.matches[0], ["x"])
        hub.results[1] = fm.Refusal("503")
        turn(q, hub)
        self.assertEqual((hub.launched, hub.opened), (["un temps"] * 4, []))

    def test_an_ignored_run_is_replaced(self):
        q = queue(one_look(ignorer=[1]))
        hub = FakeHub().add(q.matches[0], ["x"], conclusion="failure")
        turn(q, hub)
        self.assertEqual((hub.launched, hub.opened), (["un temps"] * 4, []))


class TheHalt(unittest.TestCase):
    def test_jobs_that_never_show_halt_the_queue(self):
        for hub in (FakeHub(blind=True), FakeHub(title=lambda t: "Partie " + t)):
            q = queue(one_look())
            code, _ = turn(q, hub)
            self.assertEqual((code, hub.opened), (1, [fm.HALT]))
            turn(q, hub)
            self.assertEqual(len(hub.launched), 4, "rien ne se relance tant que l'issue est ouverte")
            hub.known[fm.HALT] = False
            turn(q, hub)
            self.assertEqual(len(hub.launched), 8, "la fermer fait repartir la file")

    def test_a_refused_launch_still_waits_for_the_others(self):
        q, hub = queue(one_look()), FakeHub(refuse_after=2)
        code, said = turn(q, hub)
        self.assertEqual((code, hub.launched, hub.opened), (1, ["un temps"] * 2, []))
        self.assertIn("2 job(s) lancé(s), tous vus", said)


class TheApi(unittest.TestCase):
    """La vraie classe, sur des réponses fabriquées."""

    def hub(self, answers, **more):
        hub = fm.GitHub("theo/essai", **more)
        self.asked = []

        def call(path, body=None, raw=False):
            self.asked.append(path)
            return next(v for k, v in answers.items() if k in path)

        hub.call = call
        return hub

    def test_an_incomplete_list_is_refused(self):
        hub = self.hub({"match.yml/runs": {"total_count": 3, "workflow_runs": []}})
        with self.assertRaisesRegex(fm.Refusal, "0 éléments lus sur 3"):
            hub.match_runs(DAY, DAY)

    def test_one_query_a_day(self):
        hub = self.hub({"match.yml/runs": {"total_count": 0, "workflow_runs": []}})
        hub.match_runs(DAY - datetime.timedelta(days=2), DAY)
        self.assertEqual(len(self.asked), 3)

    def test_busy_counts_jobs_not_runs(self):
        def runs(*paths):
            return {"total_count": len(paths), "workflow_runs": [{"id": i, "path": f".github/workflows/{p}.yml"} for i, p in enumerate(paths)]}

        sweep = {"total_count": 3, "jobs": [{"id": i, "status": s} for i, s in enumerate(("completed", "queued", "in_progress"))]}
        hub = self.hub({"runs?status=in_progress": runs("match", "ci", "mutation", "file-des-matchs"), "runs?status": runs(), "/jobs": sweep})
        self.assertEqual(hub.busy(), 1 + 2)

    def test_strangers_do_not_halt_the_queue(self):
        def issue(number, author, kind="User", state="open"):
            return {"number": number, "title": fm.HALT, "state": state, "author_association": author, "user": {"type": kind}}

        self.assertEqual(self.hub({"issues": [issue(1, "NONE")]}).issues(DAY), {})
        self.assertEqual(self.hub({"issues": [issue(1, "OWNER")]}).issues(DAY), {fm.HALT: True})
        self.assertEqual(self.hub({"issues": [issue(1, "NONE", "Bot")]}).issues(DAY), {fm.HALT: True})
        # Une ancienne fermée n'en cache pas une ouverte, dans un ordre ou dans l'autre.
        for states in (("open", "closed"), ("closed", "open")):
            both = [issue(i, "OWNER", state=s) for i, s in enumerate(states)]
            self.assertEqual(self.hub({"issues": both}).issues(DAY), {fm.HALT: True})

    def test_a_result_is_read_once(self):
        log = "2026-12-25T05:00:00.0000000Z ## Match — 8+0.08\nZ Ptnml(0-2): [1, 2, 3, 4, 5], WL\nAucune perte au temps"
        answers = {"runs/7/jobs": {"total_count": 1, "jobs": [{"id": 70}]}, "jobs/70/logs": log}
        with tempfile.TemporaryDirectory() as d:
            for expected in (2, 0):
                hub = self.hub(answers, cache=pathlib.Path(d) / "c.json")
                got = hub.result(fm.Run(7, "t", "completed", "success"))
                self.assertEqual(got, {"ptnml": "1,2,3,4,5", "anomalies": 0})
                self.assertEqual(len(self.asked), expected)


class TheLog(unittest.TestCase):
    STAMP = "2026-12-25T05:53:30.1234567Z "

    def log(self, end):
        # GitHub recopie le script avant sa sortie : le titre y paraît deux fois.
        script = ['echo "## Match — ${cadence}"', 'echo "> **$anomalies ANOMALIE(S)**"', "Aucune perte au temps"]
        out = ["## Match — 8+0.08", "Ptnml(0-2): [9, 9, 9, 9, 9], WL/DD Ratio: 1.33", "Ptnml(0-2): [1, 101, 468, 125, 5], WL/DD Ratio: 1.35", *end]
        return "\n".join(self.STAMP + line for line in script + out)

    def test_the_last_vector_of_the_summary(self):
        clean = fm.read_log(self.log(["> Aucune perte au temps, aucun coup illégal, aucun moteur"]))
        self.assertEqual(clean, {"ptnml": "1,101,468,125,5", "anomalies": 0})
        lost = fm.read_log(self.log(["> **2 ANOMALIE(S)** — perte au temps, coup illégal"]))
        self.assertEqual(lost["anomalies"], 2)

    def test_what_says_nothing_of_the_anomalies_is_not_a_result(self):
        self.assertIsNone(fm.read_log(self.log([])))
        self.assertIsNone(fm.read_log("rien"))


if __name__ == "__main__":
    unittest.main()
