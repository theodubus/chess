"""Éprouve tools/file-des-matchs.py sur des GitHub fabriqués.

Tourne dans `tools/verify.sh` et dans la CI. L'outil lance des jobs sans que
personne regarde : ses fautes possibles sont d'en lancer trop, deux fois les
mêmes, ou de continuer un match douteux. Chaque cas en fabrique une.
"""
import dataclasses
import datetime
import importlib.util
import json
import pathlib
import re
import subprocess
import tempfile
import unittest
from unittest import mock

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


def queue(*matches, pause=False, since="2026-12-24", places=None, until=None):
    text = f"depuis = {since}\npause = {str(pause).lower()}\n"
    if places is not None:
        text += f"places = {json.dumps(places)}\n"
    if until is not None:
        text += f"places_jusqu_a = {until}\n"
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

    def __init__(self, other_jobs=0, blind=False, refuse_after=None, title=lambda t: t, issue_refusals=0):
        self.runs, self.results, self.known, self.opened, self.launched = [], {}, {}, [], []
        self.issue_refusals, self.reads, self.ending = issue_refusals, [], 0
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
        self.reads.append((today - since).days + 1)  # une requête par jour, au moins
        return list(self.runs)

    def result(self, run):
        answer = self.results[run.id]
        if isinstance(answer, Exception):
            raise answer
        return answer

    def busy(self):
        return self.other_jobs + sum(not r.done for r in self.runs)

    def ended(self, run):
        """Le match qui demande le tour, en cours tant que `ending` n'est pas épuisé."""
        if self.ending:
            self.ending -= 1
            return False
        self.runs = [dataclasses.replace(r, status="completed", conclusion="success") if r.id == run else r for r in self.runs]
        self.results.setdefault(run, {"ptnml": "1,2,3,4,5", "anomalies": 0})
        return True

    def issues(self, since):
        return dict(self.known)

    def open_issue(self, title, body):
        if self.issue_refusals:
            self.issue_refusals -= 1
            raise fm.Refusal("403, quota")
        self.opened.append(title)
        self.known[title] = True

    def launch(self, match):
        if self.refuse_after is not None and len(self.launched) >= self.refuse_after:
            raise fm.Refusal("502")
        self.launched.append(match.nom)
        if not self.blind:
            self.runs.append(fm.Run(len(self.runs) + 1, self.title(match.title), "queued", None, fm.ROBOT))


def turn(q, hub, **more):
    said, now = [], [0.0]

    def sleep(seconds):
        now[0] += seconds

    code = fm.turn(q, hub, DAY, sleep=sleep, say=said.append, clock=lambda: now[0], **more)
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
            self.assertRegex(m.title, f"^{fm.OWN_TITLE.pattern}$")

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

    def test_places_are_left_to_a_campaign(self):
        # Entre deux manches, la campagne n'a aucun job en cours : ses dix
        # places restent vides quand même.
        q = queue(one_look(), two_looks(), places=6)
        hub = FakeHub()
        turn(q, hub)
        self.assertEqual(hub.launched, ["un temps"] * 4 + ["deux temps"] * 2)
        # Ses jobs à elle comptent : pas un de plus au tour suivant.
        turn(q, hub)
        self.assertEqual(len(hub.launched), 6)
        # La campagne revenue, la borne du compte tient toujours.
        hub = FakeHub(other_jobs=12)
        turn(q, hub)
        self.assertEqual(len(hub.launched), 4)

    def test_places_refuses_what_it_cannot_mean(self):
        for places in (-1, 17, 6.0, True, "6"):
            with self.assertRaises(fm.Refusal, msg=repr(places)):
                queue(one_look(), places=places)
        hub = FakeHub()
        turn(queue(one_look(), places=0), hub)
        self.assertEqual(hub.launched, [])

    def test_the_places_come_back_by_themselves_when_the_campaign_ends(self):
        q = queue(one_look(jobs=16), places=4, until="2026-12-27T09:30:00Z")
        at = lambda hour, minute: datetime.datetime(2026, 12, 27, hour, minute, tzinfo=datetime.timezone.utc)
        hub = FakeHub()
        turn(q, hub, now=at(9, 29))
        self.assertEqual(len(hub.launched), 4)
        # À l'heure dite, la file reprend les seize, celles qu'elle tient comprises.
        turn(q, hub, now=at(9, 30))
        self.assertEqual(len(hub.launched), 16)
        # Un autre fuseau, la même heure ; et la borne du compte tient toujours.
        q = queue(one_look(jobs=16), places=4, until="2026-12-27T10:30:00+01:00")
        hub = FakeHub(other_jobs=10)
        turn(q, hub, now=at(9, 30))
        self.assertEqual(len(hub.launched), 6)

    def test_an_end_of_places_refuses_what_it_cannot_mean(self):
        # Sans fuseau, une heure ne dit pas quand ; une date seule, un entier, un texte non plus.
        for until in ("2026-12-27T09:30:00", "2026-12-27", "9", '"2026-12-27T09:30:00Z"'):
            with self.assertRaises(fm.Refusal, msg=until):
                queue(one_look(), places=4, until=until)
        with self.assertRaises(fm.Refusal):
            queue(one_look(), until="2026-12-27T09:30:00Z")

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


class TheEarlyStop(unittest.TestCase):
    """L'abandon à six jobs (ADR-0056)."""

    BAD = ABANDONED[:3] + twelve(117, 107)[:3]
    GOOD = twelve(107, 117)[:6]

    def after(self, vectors, **more):
        q = queue(one_look(jobs=3), two_looks(abandon=True))
        hub = FakeHub().add(q.matches[1], vectors, **more)
        _, said = turn(q, hub)
        return hub, said

    def test_six_first(self):
        hub, _ = self.after([])
        self.assertEqual(hub.launched, ["un temps"] * 3 + ["deux temps"] * 6)

    def test_nothing_before_the_six_are_done(self):
        for done in (self.GOOD[:5], self.BAD[:5]):
            hub, _ = self.after(done, running=1)
            self.assertEqual(hub.launched, ["un temps"] * 3)

    def test_a_bad_start_ends_the_match(self):
        hub, said = self.after(self.BAD)
        self.assertEqual((hub.launched, hub.opened), (["un temps"] * 3, []))
        self.assertIn("le verdict revient à une session", said)
        self.assertNotRegex(said, r"Elo|ADOPT|ABANDON|[+-]\d")

    def test_a_fair_start_goes_on_to_twelve(self):
        hub, _ = self.after(self.GOOD)
        self.assertEqual(hub.launched, ["un temps"] * 3 + ["deux temps"] * 6)

    def test_then_the_two_looks_are_unchanged(self):
        hub, _ = self.after(EXTENDED)
        self.assertEqual(hub.launched, ["deux temps"] * 12 + ["un temps"] * 3)
        hub, _ = self.after(EXTENDED[:7])
        self.assertEqual(hub.launched, ["un temps"] * 3 + ["deux temps"] * 5)

    def test_a_repeated_job_stops_the_match(self):
        hub, _ = self.after(self.GOOD[:5] + self.GOOD[:1])
        self.assertEqual(hub.opened, ["File des matchs : deux temps arrêté, run 6"])

    def test_only_with_two_looks(self):
        for wrong in ({"abandon": 6}, {"abandon": "oui"}):
            with self.assertRaises(fm.Refusal):
                queue(two_looks(**wrong))
        with self.assertRaises(fm.Refusal):
            queue(one_look(abandon=True))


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
            hub.runs.clear()
            turn(q, hub)
            self.assertEqual(len(hub.launched), 8, "la fermer fait repartir la file")

    def test_only_the_launched_jobs_count_as_seen(self):
        # Deux jobs d'avant, au même titre, ne passent pas pour les deux perdus.
        q = queue(one_look())
        hub = FakeHub(blind=True).add(q.matches[0], running=2)
        turn(q, hub)
        self.assertEqual((len(hub.launched), hub.opened), (2, [fm.HALT]))
        # Un seul vu sur quatre n'est pas quatre vus.
        titles = iter([True, False, False, False])
        hub = FakeHub(title=lambda t: t if next(titles) else "Partie " + t)
        turn(q, hub)
        self.assertEqual(hub.opened, [fm.HALT])

    def test_a_strange_job_that_ended_holds_nothing(self):
        hub = FakeHub()
        hub.runs.append(fm.Run(1, "Partie", "completed", "success", fm.ROBOT))
        turn(queue(one_look()), hub)
        self.assertEqual(len(hub.launched), 4)

    def test_the_wait_leaves_calls_for_the_issue(self):
        # Mille requêtes par heure : relire toute la fenêtre en prenait mille et
        # une au onzième jour, et l'issue ne s'ouvrait plus (revue de L-0081).
        hub = FakeHub(blind=True)
        turn(queue(one_look(), since="2026-11-25"), hub)
        self.assertEqual(hub.opened, [fm.HALT])
        self.assertLess(sum(hub.reads), 200)

    def test_a_refused_issue_is_tried_again(self):
        hub = FakeHub(blind=True, issue_refusals=4)
        turn(queue(one_look()), hub)
        self.assertEqual(hub.opened, [fm.HALT])

    def test_without_the_issue_its_own_strange_jobs_hold_the_queue(self):
        q, hub = queue(one_look(jobs=24)), FakeHub(title=lambda t: "Partie " + t, issue_refusals=5)
        with self.assertRaises(fm.Refusal):
            turn(q, hub)
        self.assertEqual((len(hub.launched), hub.opened), (16, []))
        hub.runs = hub.runs[:1]  # quinze ont fini, des places se libèrent
        code, _ = turn(q, hub)
        self.assertEqual((code, len(hub.launched), hub.opened), (1, 16, [fm.HALT]))

    def test_a_withdrawn_match_or_a_job_by_hand_holds_nothing(self):
        gone = queue(one_look(nom="retiré", candidat=B, reglages="SR_X=3")).matches[0]
        hub = FakeHub().add(gone, running=1)
        hub.runs = [dataclasses.replace(hub.runs[0], author=fm.ROBOT)]
        hub.runs.append(fm.Run(2, "Match à la main, une sonde", "in_progress", None, "theodubus"))
        code, _ = turn(queue(one_look()), hub)
        self.assertEqual((code, len(hub.launched), hub.opened), (0, 4, []))

    def test_a_refused_launch_still_waits_for_the_others(self):
        q, hub = queue(one_look()), FakeHub(refuse_after=2)
        code, said = turn(q, hub)
        self.assertEqual((code, hub.launched, hub.opened), (1, ["un temps"] * 2, []))
        self.assertIn("2 job(s) lancé(s), tous vus", said)
        code, _ = turn(q, FakeHub(refuse_after=0))
        self.assertEqual(code, 1, "un tour qui n'a rien pu lancer se voit")

    def test_the_api_may_fail_while_waiting(self):
        q, hub = queue(one_look()), FakeHub()
        read, fails = hub.match_runs, iter([False, True, True, False])  # un tour, trois lectures d'attente

        def flaky(since, today):
            if next(fails):
                raise fm.Refusal("502")
            return read(since, today)

        hub.match_runs = flaky
        code, _ = turn(q, hub)
        self.assertEqual((code, len(hub.launched), hub.opened), (0, 4, []))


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

    def test_the_runners_gh_wants_an_option_to_give_a_log(self):
        # Son refus, copié du premier tour à blanc (run 51764271587).
        refusal = "the response contains terminal escape sequences; pass --allow-escape-sequences to output it anyway"

        def gh(newer):
            def run(command, **_):
                asked = "--allow-escape-sequences" in command
                if newer == asked:
                    return subprocess.CompletedProcess(command, 0, "\x1b[36mle journal", "")
                return subprocess.CompletedProcess(command, 1, "", refusal if newer else "unknown flag")

            return run

        for newer in (True, False):
            with mock.patch.object(fm.subprocess, "run", gh(newer)):
                self.assertIn("le journal", fm.GitHub("theo/essai").call("actions/jobs/1/logs", raw=True))

    def test_what_a_launch_sends(self):
        hub, sent = fm.GitHub("theo/essai"), []
        hub.call = lambda path, body=None: sent.append((path, body))
        (m,) = queue(one_look(candidat=D, cadence="12+0", reglages="SR_X=1")).matches
        hub.launch(m)
        given = {"candidat": D, "reference": D, "cadence": "12+0", "parties": "1400", "graine": "auto"}
        self.assertEqual(
            sent,
            [("actions/workflows/match.yml/dispatches", {"ref": "main", "inputs": {**given, "reglages_candidat": "SR_X=1"}})],
        )

    def test_an_incomplete_list_is_refused(self):
        hub, slept = self.hub({"match.yml/runs": {"total_count": 3, "workflow_runs": []}}), []
        hub.sleep = slept.append
        with self.assertRaisesRegex(fm.Refusal, "0 éléments lus sur 3"):
            hub.match_runs(DAY, DAY)
        self.assertEqual((len(self.asked), len(slept)), (fm.READS, fm.READS - 1))

    def test_a_list_that_moved_while_read_is_read_again(self):
        # Le deuxième tour sur GitHub, run 51781380016 : 19 lus sur 20 annoncés, puis 18 sur 18.
        hub, answers, slept = fm.GitHub("theo/essai"), [(20, 19), (18, 18)], []
        hub.sleep = slept.append

        def call(path):
            total, given = answers.pop(0)
            return {"total_count": total, "workflow_runs": [{"id": i} for i in range(given)]}

        hub.call = call
        self.assertEqual(len(hub.pages("actions/runs?status=in_progress", "workflow_runs")), 18)
        self.assertEqual(slept, [fm.READ_AGAIN])

    def test_every_page_from_the_oldest_run(self):
        # L'API rend le plus récent d'abord ; le premier regard veut les douze premiers lancés.
        hub = fm.GitHub("theo/essai")
        newest_first = [
            {"id": i, "display_title": "t", "status": "queued", "conclusion": None, "actor": {"login": "x"}}
            for i in range(150, 0, -1)
        ]

        def call(path):
            page = int(path.rsplit("page=", 1)[1])
            return {"total_count": 150, "workflow_runs": newest_first[100 * (page - 1) : 100 * page]}

        hub.call = call
        self.assertEqual([r.id for r in hub.match_runs(DAY, DAY)], list(range(1, 151)))

    def test_an_old_halt_still_holds(self):
        hub = fm.GitHub("theo/essai")
        old = {"number": 1, "title": fm.HALT, "state": "open", "author_association": "OWNER", "user": {"type": "User"}}
        # Sans mouvement depuis la date de la file, elle ne sort que sans borne de date.
        hub.call = lambda path: [] if "since=" in path else [old]
        self.assertEqual(hub.issues(DAY), {fm.HALT: True})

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
        # Le job qui relance la file vient d'abord : c'est le nom qui choisit.
        jobs = [{"id": 71, "name": "Relancer la file"}, {"id": 70, "name": "Match"}]
        answers = {"runs/7/jobs": {"total_count": 2, "jobs": jobs}, "jobs/70/logs": log}
        with tempfile.TemporaryDirectory() as d:
            for expected in (2, 0):
                hub = self.hub(answers, cache=pathlib.Path(d) / "c.json")
                got = hub.result(fm.Run(7, "t", "completed", "success"))
                self.assertEqual(got, {"ptnml": "1,2,3,4,5", "anomalies": 0})
                self.assertEqual(len(self.asked), expected)


class TheCall(unittest.TestCase):
    """Un match qui finit demande un tour : `match.yml`, job `relance`."""

    def test_the_place_of_the_caller_is_given(self):
        q = queue(two_looks())
        for ending, launched in ((0, 1), (3, 1), (10_000, 0)):
            hub = FakeHub(other_jobs=fm.MAX_JOBS - 1).add(q.matches[0], running=1)
            hub.ending = ending
            with self.subTest(ending=ending):
                self.assertEqual(turn(q, hub, caller=1)[0], 0)
                self.assertEqual(len(hub.launched), launched)

    def test_by_hand_nothing_is_waited_for(self):
        hub = FakeHub()
        hub.ended = lambda run: self.fail("aucun match n'a demandé ce tour")
        self.assertEqual(turn(queue(one_look()), hub)[0], 0)

    def test_what_a_run_says_of_its_end(self):
        for status, ended in (("in_progress", False), ("completed", True)):
            hub = fm.GitHub("theo/essai")
            hub.call = lambda path, status=status: {"actions/runs/7": {"status": status}}[path]
            self.assertIs(hub.ended(7), ended)

    def test_the_two_workflows_agree(self):
        # Une entrée que l'autre ne connaît pas ferait refuser la demande, et la
        # file s'arrêterait sans rien dire.
        flows = fm.ROOT / ".github/workflows"
        match, tour = ((flows / f).read_text() for f in ("match.yml", "file-des-matchs.yml"))
        asks = match.split("\n  relance:\n", 1)[1]
        for given in ("a_blanc", "demande_par"):
            self.assertIn(f"-f {given}=", asks)
            self.assertRegex(tour, rf"(?m)^      {given}:$")
        self.assertIn("gh workflow run file-des-matchs.yml", asks)
        self.assertIn("--demande-par", tour)
        # Les noms par lesquels les outils choisissent un job.
        self.assertIn("\n  match:\n    name: Match\n", match)
        self.assertTrue(asks.startswith("    name: Relancer la file\n"))
        # Le droit de lancer n'est que dans ce job-là, jamais dans celui qui joue.
        self.assertEqual(match.count("actions: write"), 1)
        self.assertIn("actions: write", asks)
        self.assertIn("\npermissions:\n  contents: read\n", match)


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
