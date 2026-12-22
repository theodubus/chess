"""Éprouve tools/mesure-lot.py sur une session fabriquée dont chaque compte est connu.

Tourne dans `tools/verify.sh` et dans la CI. Une mesure fausse ne plante pas :
elle donne un chiffre, qu'on croit. Les attendus sont donc écrits ici à la main,
jamais recalculés par le code qu'ils jugent.
"""
import importlib.util
import json
import pathlib
import subprocess
import sys
import tempfile
import unittest

ICI = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("mesure_lot", ICI / "mesure-lot.py")
ml = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ml)

SESSION = "abc"
# Au-delà de ce qu'un extrait garde d'une commande : la nature se note à
# l'extraction, sur la commande entière, sinon cet appel passerait au travail.
LOIN = "/un/dossier" * 8


def appel(minute, requete, outils=(), entree=1, lu=100, ecrit=10, sortie=2, modele="un-modele", cinq=0):
    blocs = [{"type": "tool_use", "id": f"{requete}-{i}", "name": n, "input": e} for i, (n, e) in enumerate(outils)]
    return {"type": "assistant", "timestamp": f"2026-12-10T10:{minute:02}:00.000Z", "requestId": requete,
            "message": {"model": modele, "content": blocs or [{"type": "text", "text": "dit"}],
                        "usage": {"input_tokens": entree, "cache_read_input_tokens": lu,
                                  "cache_creation_input_tokens": ecrit, "output_tokens": sortie,
                                  "cache_creation": {"ephemeral_5m_input_tokens": cinq,
                                                     "ephemeral_1h_input_tokens": ecrit - cinq}}}}


def resultat(minute, outil, texte="fait", erreur=False):
    return {"type": "user", "timestamp": f"2026-12-10T10:{minute:02}:01.000Z",
            "message": {"content": [{"type": "tool_result", "tool_use_id": outil, "content": texte, "is_error": erreur}]}}


CONVERSATION = [
    appel(0, "r1", [("Skill", {"skill": "socle-batch"})]), resultat(0, "r1-0"),
    # une réponse en deux blocs : même requête, même usage, la sortie qui croît
    appel(1, "r2", [("Bash", {"command": f"cd {LOIN} && python3 .socle/socle show T-0001"})], sortie=1),
    {**appel(1, "r2", sortie=7), "message": {**appel(1, "r2", sortie=7)["message"], "content": [
        {"type": "tool_use", "id": "r2-b", "name": "Read", "input": {"file_path": "/a/b.rs"}}]}},
    resultat(1, "r2-0"), resultat(1, "r2-b", "absent", True),
    appel(2, "r3", [("mcp__claude-code-remote__send_later", {"at": "demain"})]), resultat(2, "r3-0"),
    appel(3, "r4", [("Edit", {"file_path": "/d/memory/active.md"})]), resultat(3, "r4-0"),
    # deux refus d'un outil : l'un que le socle trace aussi, l'autre d'un hook de chess
    appel(4, "r5", [("Bash", {"command": "echo x > $1"})]),
    resultat(4, "r5-0", "PreToolUse:Bash hook error: chemin inconnu", True),
    appel(5, "r6", [("Bash", {"command": "for i in 1; do sleep 1; done"})]),
    resultat(5, "r6-0", "PreToolUse:Bash hook error: Attente au premier plan", True),
    # une erreur ordinaire n'est pas un refus, et citer la phrase non plus
    appel(6, "r7", [("Bash", {"command": "cargo test"})]), resultat(6, "r7-0", "exit 1", True),
    appel(7, "r8", [("Grep", {"pattern": "x"})]), resultat(7, "r8-0", "PreToolUse:Bash hook error: cité"),
    appel(8, "r9"),
    appel(9, "synthese", modele="<synthetic>"),
]
SOUS_AGENT = [appel(5, "s1", [("Bash", {"command": "cargo build"})], lu=1000, cinq=10),
              appel(6, "s2", [("Skill", {"skill": "socle-review"})], lu=1000, cinq=10)]
TRACE = [
    ("2026-12-10T10:04:00+00:00", "PreToolUse", SESSION, "Bash"),
    ("2026-12-10T10:04:00+00:00", "Refus", SESSION, "PreToolUse:Bash — chemin inconnu"),
    ("2026-12-10T10:06:30+00:00", "Refus", "", "git-pre-commit:memoire.lectures"),
    ("2026-12-10T10:08:30+00:00", "Refus", SESSION, "Stop:liens"),
    ("2026-12-10T09:00:00+00:00", "Refus", "", "git-pre-commit:d-avant"),
    ("2026-12-10T12:00:00+00:00", "Refus", "", "git-pre-commit:d-apres"),
    ("2026-12-10T10:07:00+00:00", "Refus", "autre", "Stop:d-une-autre-session"),
]
REFUS = [("PreToolUse:Bash", "socle"), ("PreToolUse:Bash", "autre hook"), ("git-pre-commit", "socle"),
         ("Stop", "socle")]


class MesureLot(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dossier = pathlib.Path(tmp.name)
        self.transcription = self.dossier / f"{SESSION}.jsonl"
        self.transcription.write_text("\n".join(map(json.dumps, CONVERSATION)) + '\n{"coupé')
        sous = self.dossier / SESSION / "subagents"
        sous.mkdir(parents=True)
        (sous / "agent-1.jsonl").write_text("\n".join(map(json.dumps, SOUS_AGENT)))
        self.trace = self.dossier / "hooks.log"
        self.trace.write_text("\n".join("\t".join(t) for t in TRACE) + "\n")

    def lot(self, debut, fin, dossier="closed/"):
        d = self.dossier / "memory/backlog" / dossier
        d.mkdir(parents=True, exist_ok=True)
        (d / "L-0001-essai.md").write_text(
            f"# L-0001 — Un essai\n\n> statut : fait · utilisation-début : {debut} · ref : x · utilisation-fin : {fin}\n")

    def test_les_appels_et_leurs_jetons(self):
        appels, _ = ml.lire_transcription(self.transcription, self.trace)
        self.assertEqual(len(appels), 11)  # neuf de la conversation, deux du sous-agent ; ni doublon ni synthétique
        self.assertEqual([a["sous_agent"] for a in appels if a["sous_agent"]], ["agent-1", "agent-1"])
        self.assertEqual(sum(a["cinq"] for a in appels), 20)
        self.assertEqual(sum(a["lu"] for a in appels), 9 * 100 + 2 * 1000)
        self.assertEqual(sum(a["ecrit"] for a in appels), 110)
        self.assertEqual(sum(a["sortie"] for a in appels), 10 * 2 + 7)
        r2 = next(a for a in appels if len(a["outils"]) == 2)
        self.assertEqual(r2["issues"], ["ok", "erreur"])

    def test_la_nature_de_chaque_appel(self):
        appels, _ = ml.lire_transcription(self.transcription, self.trace)
        natures = [a["nature"] for a in appels if not a["sous_agent"]]
        self.assertEqual(natures, ["skill du socle", "commande du socle", "outil de session", "mémoire",
                                   "travail", "travail", "travail", "travail", "réponse sans outil"])
        self.assertEqual([a["nature"] for a in appels if a["sous_agent"]], ["travail", "skill du socle"])
        for outil, attendu in {"Skill:lancer-un-match": "travail", "Bash:cat .socle/policy.toml": "mémoire",
                               "Bash:grep x engine/src/memory.rs": "travail", "Edit": "écriture, chemin non gardé",
                               "mcp__claude-code-remote__request_credential": "travail"}.items():
            self.assertEqual(ml.nature([outil]), attendu, outil)
        self.assertEqual(ml.nature(["Bash:cargo test", "Skill:socle-review"]), "skill du socle")

    def test_les_refus(self):
        _, refus = ml.lire_transcription(self.transcription, self.trace)
        # celui que les deux sources portent compte une fois
        self.assertEqual([(r["etage"], r["origine"]) for r in refus], REFUS)
        self.assertEqual([r["detail"] for r in refus],
                         ["chemin inconnu", "Attente au premier plan", "memoire.lectures", "liens"])

    def test_les_appels_que_le_socle_refuse(self):
        appels, refus = ml.lire_transcription(self.transcription, self.trace)
        refuses = ml.refuses_par_le_socle(appels, refus)
        # l'appel refusé, celui du commit, le dernier avant la fin de tour ; pas celui que chess a refusé
        self.assertEqual([a["heure"][11:16] for a in refuses], ["10:04", "10:06", "10:08"])
        # la trace est à la seconde : un refus y précède parfois l'appel qu'il refuse
        a = {**appels[0], "heure": "2026-12-10T10:00:00.900Z"}
        deux = [{"heure": "2026-12-10T10:00:00+00:00", "origine": "socle"}] * 2
        self.assertEqual(ml.refuses_par_le_socle([a], deux), [a])
        self.assertEqual(ml.refuses_par_le_socle([a], [{"heure": "2026-12-10T09:59:58+00:00", "origine": "socle"}]), [])

    def test_une_ecriture_sans_detail_vaut_cinq_minutes(self):
        ligne = appel(0, "r1")
        del ligne["message"]["usage"]["cache_creation"]
        self.transcription.write_text(json.dumps(ligne))
        a = ml.lire_conversation(self.transcription, "")[0][0]
        self.assertEqual((a["ecrit"], a["cinq"]), (10, 10))

    def test_un_extrait_rend_ce_que_rendait_la_transcription(self):
        self.lot("2 %, 3 %", "4 %, 5 %")
        source = ml.lire_transcription(self.transcription, self.trace)
        extrait = self.dossier / f"{SESSION}.tsv"
        extrait.write_text(ml.ecrire_extrait(*source))
        relu = ml.lire_extrait(extrait)
        self.assertEqual(ml.rapport("L-0001", [("s", *relu)], self.dossier),
                         ml.rapport("L-0001", [("s", *source)], self.dossier))
        self.assertNotIn("fait\t", extrait.read_text())  # aucun résultat d'outil

    def test_un_extrait_ecrit_a_la_main(self):
        extrait = self.dossier / "main.tsv"
        extrait.write_text("source\theure\tsous-agent\tentrée\tcache lu\tcache écrit\tsortie\toutils\n"
                           "modèle\t2026-12-21T12:00:00Z\tnon\t2\t50\t5\t3\tBash:ls | tail=ok | Skill:socle-batch=ok\n"
                           "modèle\t2026-12-21T12:01:00Z\toui\t2\t50\t5\t3\tEdit=erreur\n"
                           "hook\t2026-12-21T12:02:00+00:00\t\t\t\t\t\tPreToolUse:Bash\n"
                           "hook\t2026-12-21T12:03:00+00:00\t\t\t\t\t\tRefus:git-pre-commit:hooks.filtre\n"
                           "hook\t2026-12-21T12:04:00+00:00\t\t\t\t\t\tRefus:PreToolUse:Write\n")
        appels, refus = ml.lire_extrait(extrait)
        self.assertEqual([a["nature"] for a in appels], ["skill du socle", "écriture, chemin non gardé"])
        self.assertEqual([(r["origine"], r["etage"], r["detail"]) for r in refus],
                         [("socle", "git-pre-commit", "hooks.filtre"),
                          ("socle", "PreToolUse:Write", "(détail non gardé)")])

    def test_le_rapport(self):
        self.lot("10 % @ 2026-12-10T15:00:00Z, 40 % @ 2026-12-14T08:00:00Z",
                 "31.5 % @ 2026-12-10T15:00:30Z, 2 % @ 2026-12-21T08:00:00Z")
        texte = ml.rapport("L-0001", [("s", *ml.lire_transcription(self.transcription, self.trace))], self.dossier)
        self.assertIn("- cinq heures : +21.5 points (10 % → 31.5 %)", texte)
        self.assertIn("- semaine : illisible, deux fenêtres", texte)
        self.assertNotIn("quotas doublés", texte)
        # un appel de la conversation vaut 1 + 2 × 10 + 10 + 10 = 41, r2, qui sort 7 jetons, 66 ; un du
        # sous-agent 1 + 1,25 × 10 + 100 + 10 = 123,5 : 8 × 41 + 66 + 2 × 123,5 = 641
        self.assertIn("| **ensemble** | 11 | 2 | 3 021 | 641 | 4 |", texte)
        self.assertIn("Sous-agent agent-1 : 2 appels, 38,5 % du coût.", texte)
        # skills (41 et 123,5), commande (66), refusés (r5, r7 et r9, 41 chacun) : 353,5 sur 641
        self.assertIn("qu'il refuse : 6 appels sur 11 (54,5 %), 55,1 % du coût.", texte)
        self.assertIn("la mémoire : 8 appels sur 11 (72,7 %), 67,9 % du coût.", texte)
        self.assertIn("Appels refusés par le socle : 3 sur 11 (27,3 %).", texte)
        self.assertIn("4. 2026-12-10T10:08:30+00:00 · socle · Stop · liens — s", texte)

    def test_les_points_qui_ne_se_lisent_pas(self):
        self.lot("10 %, 40 %", "31 %, 42 %", dossier="")
        self.assertIn("sans remise à zéro notée", ml.points("L-0001", self.dossier)[1][0][1])
        self.lot("inconnue", "31 %, 42 %", dossier="")
        self.assertIn("un relevé manque", ml.points("L-0001", self.dossier)[1][1][1])
        with self.assertRaises(ml.Refus):
            ml.points("L-0002", self.dossier)

    def test_les_quotas_doubles_se_disent(self):
        self.lot("2 %, 3 %", "4 %, 5 %")
        for jour, dit in {"2026-12-20": False, "2026-12-21": True, "2027-01-04": True, "2027-01-05": False}.items():
            a = {"heure": f"{jour}T10:00:00Z", "sous_agent": "", "entree": 1, "lu": 1, "ecrit": 1, "cinq": 0, "sortie": 1,
                 "nature": ml.TRAVAIL}
            self.assertEqual("quotas doublés" in ml.rapport("L-0001", [("s", [a], [])], self.dossier), dit, jour)

    def test_une_source_vide_ou_etrangere_echoue(self):
        vide = self.dossier / "vide.jsonl"
        vide.write_text("")
        autre = self.dossier / "autre.tsv"
        autre.write_text("run\tn/s\n1\t2\n")
        for source in (vide, autre):
            with self.assertRaises(ml.Refus, msg=str(source)):
                ml.lire(source, self.trace)
        r = subprocess.run([sys.executable, ICI / "mesure-lot.py", "mesurer", "L-0053", vide], capture_output=True, text=True)
        self.assertEqual((r.returncode, r.stdout), (1, ""))


if __name__ == "__main__":
    unittest.main()
