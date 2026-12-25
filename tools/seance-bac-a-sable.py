"""Le bac à sable d'une séance d'entraînement : son script joué sans carte ni réseau.

    python3 tools/seance-bac-a-sable.py [scénario ...]      défaut : tous

Chaque séance se lance sans surveillance et coûte à Théo une nuit de carte :
son script s'éprouve ici d'abord (skill `preparer-une-seance`, point 2). Tout
ce qu'il appelle est remplacé par un faux — `cargo`, `gh`, `nvidia-smi`, `df`,
`systemd-inhibit`, `systemctl`, `busctl`, `rustup`, `sleep` —, le dépôt distant
est un dépôt local, et chaque scénario part d'un dossier et d'un environnement
vides. Rien n'en sort.

LE FAUX ENTRAÎNEUR NE S'INVENTE PAS SA SORTIE : il la reprend, ligne à ligne,
de la sortie réelle du dernier réseau (`REFERENCE`), dont il ne change que les
données, les étapes, le nom et les numéros de superlot. Un faux resté à un
ancien format a déjà laissé passer un contrôle qui refusait un réseau sain. Il
lit l'architecture dans l'arbre qu'on lui donne, relit les fausses données et
refuse un `--attendu` faux, comme le vrai.

`BAC_SCRIPT` nomme un autre script à jouer à la place de celui du dépôt : une
copie où l'on casse une ligne, pour voir le banc tomber.

Pour la séance suivante : `SCRIPT`, `REFERENCE`, et les scénarios qu'elle
change. Ce fichier est à la fois le banc et, sous le nom d'un des faux, le faux
lui-même.
"""
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
SCRIPT = "seance-b22.sh"
# La sortie du réseau qui joue, celle dont les trois reprennent les données ;
# et celle de e125te, le dernier réseau aux étapes de cette séance.
MODELE, ID_MODELE, TAILLE_MODELE = "n10r16h512g", "768x16hm-512-s8-800", 12600384
REFERENCE = RACINE / f"reseaux/{MODELE}-{ID_MODELE}.sortie.txt"
ETAPES_DE = RACINE / "reseaux/e125te-768x16hm-512-s8-400.sortie.txt"
BRANCHE = "reseau/b22"
B, L, S = "n10r16h512g400", "n10r16h768g400", "n10r16h512s16g400"
# Chaque réseau, son identifiant et sa taille, écrits ici à la main et non
# calculés comme dans le faux entraîneur.
RESEAUX = {B: ("768x16hm-512-s8-400", 12600384), L: ("768x16hm-768-s8-400", 18900544),
           S: ("768x16hm-512-s16-400", 12616768)}
FAUX = ["cargo", "gh", "nvidia-smi", "df", "systemd-inhibit", "systemctl", "busctl", "rustup", "sleep"]


# ---- Les faux. `BAC` nomme le dossier du scénario : `pannes.json` dit ce qui
# doit échouer, `appels.txt` garde chaque appel.
def registres(depot):
    jobs = {}
    for gen in ("b23", "b24"):
        colonnes = None
        for ligne in (Path(depot) / f"tools/{gen}-jobs.tsv").read_text(encoding="utf-8").splitlines():
            champs = ligne.split("\t")
            if ligne.startswith("#"):
                continue
            if colonnes is None:
                colonnes = champs
                continue
            job = dict(zip(colonnes, champs))
            jobs[job["run"]] = (gen, int(job["parties"]), int(job["positions"]), job)
    return jobs


def ecrire_job(dossier, run, parties, positions):
    dossier.mkdir(parents=True, exist_ok=True)
    for i in range(4):
        part = [n // 4 + (n % 4 if i == 0 else 0) for n in (parties, positions)]
        (dossier / f"nnue-{run}-{i}.vf").write_text(f"{part[0]} {part[1]}")


def faux_gh(bac, pannes, args):
    if args[:2] == ["auth", "status"]:
        return 1 if pannes.get("gh_deconnecte") else 0
    run, cible = args[2], Path(args[args.index("-D") + 1])
    assert args[:2] == ["run", "download"] and args[args.index("-n") + 1] == f"nnue-{run}", args
    faits = bac / "telecharges"
    n = int(faits.read_text()) + 1 if faits.exists() else 1
    faits.write_text(str(n))
    if pannes.get("telechargement") == n:
        cible.mkdir(parents=True)
        (cible / f"nnue-{run}-0.vf").write_text("1")
        return 1
    _, parties, positions, _ = registres(os.environ["BAC_REGISTRES"])[run]
    ecrire_job(cible, run, parties, positions)
    return 0


def faux_cargo(bac, pannes, args):
    assert args[0] == "run" and "--locked" in args and "--release" in args, args
    assert args[args.index("--features") + 1] == "cuda", args
    arbre = Path(args[args.index("--manifest-path") + 1]).parents[2]
    args = args[args.index("--") + 1:]
    attendu = etapes = sortie = None
    etapes, dossiers = [], []
    i = 0
    while i < len(args):
        if args[i].startswith("--"):
            if args[i] == "--attendu":
                attendu = args[i + 1]
            elif args[i] == "--etape":
                etapes.append(args[i + 1].split(":"))
            elif args[i] == "--sortie":
                sortie = args[i + 1]
            else:
                sys.exit(f"option inconnue du faux entraîneur : {args[i]}")
            i += 2
        else:
            dossiers.append(Path(args[i]))
            i += 1
    moteur = (arbre / "engine/src/nnue.rs").read_text(encoding="utf-8")
    arch = re.search(r"^pub const ARCH: Arch = Arch \{\n(.*?)^\};$", moteur, re.M | re.S).group(1)
    seaux = int(re.search(r"^    king_buckets: Some\(KING_BUCKETS_(\d+)\),$", arch, re.M).group(1))
    sorties = int(re.search(r"^    output_buckets: (\d+),$", arch, re.M).group(1))
    largeur = int(re.search(r"^pub const HIDDEN: usize = (\d+);$", moteur, re.M).group(1))
    octets = 2 * (768 * seaux * largeur + largeur + sorties * (2 * largeur + 1))
    octets = (octets + 63) // 64 * 64
    ident = f"768x{seaux}hm-{largeur}-s{sorties}"
    # Un dossier de compilation par arbre : le binaire d'un autre servirait le
    # réseau d'un autre.
    cible = Path(os.environ["CARGO_TARGET_DIR"])
    cible.mkdir(parents=True, exist_ok=True)
    marque = cible / "arbre.txt"
    assert not marque.exists() or marque.read_text() == str(arbre), f"{cible} sert déjà {marque.read_text()}"
    marque.write_text(str(arbre))
    total = sum(int(e[0]) for e in etapes)
    essai = sortie.startswith("essai-")
    if pannes.get("taille") == sortie:
        octets -= 64

    def dire(*lignes):
        print("\n".join(lignes), flush=True)

    vraie = REFERENCE.read_text(encoding="utf-8").split("\n")
    rang = {t: next(i for i, l in enumerate(vraie) if l.startswith(t)) for t in ("== 1.", "== 2.", "== 3.")}
    dire(vraie[0], "     Running `target/release/shallowred-nnue-train …`", vraie[rang["== 1."]])
    lus = [0, 0]
    for dossier in dossiers:
        for vf in sorted(dossier.glob("*.vf")):
            parties, positions = map(int, vf.read_text().split())
            lus = [lus[0] + parties, lus[1] + positions]
            dire(f"  {vf}  {parties} parties  {positions} positions")
    dire(f"  total : {lus[0]} parties, {lus[1]} positions")
    if attendu != f"{lus[0]}:{lus[1]}":
        dire(f"ÉCHEC — les données ne retombent pas sur les résumés : {lus[0]}:{lus[1]} lus, {attendu} attendus")
        return 1
    # Les lignes d'étape de la vraie sortie, refaites depuis les arguments.
    recette = [f"  {total} superlots en {len(etapes)} étapes, perte ^2, lot 16384, ply ≥ 16"]
    for i, (n, a, b, c, d) in enumerate(etapes, 1):
        if pannes.get("recette") == sortie and i == 3:
            d = "0.4"
        recette.append(f"  étape {i} : {n} superlots, pas {a} → {b}, wdl {c} → {d}")
    debut = rang["== 2."]
    premier = next(i for i in range(debut, len(vraie)) if vraie[i].startswith("superbatch "))
    dire(vraie[debut], *recette)
    for ligne in vraie[debut + 1 + len(recette):premier]:
        if not ligne.startswith("  étape "):
            dire(ligne.replace("800", str(total)).replace(ID_MODELE[:-4], ident).replace(MODELE, sortie))
        elif ligne.startswith("  étape 1 "):
            dire(*recette[1:])
    fin = next(l for l in vraie[premier:] if "| time " in l)
    base = Path(sortie)
    for lot in range(1, total + 1):
        dire(fin.replace("superbatch \x1b[36m1\x1b", f"superbatch \x1b[36m{lot}\x1b"))
        if lot % 10 == 0:
            point = base / f"shallowred-{ident}-{lot}"
            point.mkdir(parents=True, exist_ok=True)
            (point / "raw.bin").write_text("")
        if not essai and pannes.get("panne") == [sortie, lot]:
            dire("ÉCHEC — panne simulée")
            return 1
        if not essai and pannes.get("coupure") == [sortie, lot]:
            os.killpg(os.getpgid(0), signal.SIGKILL)
    dossier = base / f"shallowred-{ident}-{total}"
    dossier.mkdir(parents=True, exist_ok=True)
    with open(dossier / "quantised.bin", "wb") as f:
        f.write(sortie.encode())
        f.truncate(octets)
    (dossier / "log.txt").write_text("superlot,perte\n")
    for ligne in vraie[rang["== 3."] - 2:]:
        ligne = ligne.replace(f"{MODELE}/", f"{sortie}/").replace(ID_MODELE, f"{ident}-{total}")
        dire(ligne.replace(str(TAILLE_MODELE), str(octets)))
    return 0


def jouer_le_faux(nom, args):
    bac = Path(os.environ["BAC"])
    pannes = json.loads((bac / "pannes.json").read_text())
    if not (nom == "df" or nom == "nvidia-smi"):
        with open(bac / "appels.txt", "a", encoding="utf-8") as f:
            f.write(json.dumps([nom, *args]) + "\n")
    if nom == "cargo":
        return faux_cargo(bac, pannes, args)
    if nom == "gh":
        return faux_gh(bac, pannes, args)
    if nom == "nvidia-smi":
        print("| NVIDIA-SMI 595.91.07    Driver Version: 595.91.07    CUDA Version: 13.2 |")
    if nom == "df":
        libre = 1_000_000 if pannes.get("disque_plein") else 500_000_000
        print(f"Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/faux 900000000 1 {libre} 1% /")
    if nom == "busctl":
        print('s "yes"')
    if nom == "systemd-inhibit":
        with open(bac / "pids", "a") as f:
            f.write(f"{os.getpid()}\n")
        os.execv("/usr/bin/sleep", ["sleep", "infinity"])
    return 0


# ---- Le banc.
def sh(*commande, cwd=None):
    r = subprocess.run(commande, cwd=cwd, capture_output=True, text=True)
    if r.returncode:
        raise RuntimeError(f"{commande} : {r.stdout}{r.stderr}")
    return r.stdout.strip()


def vivant(pid):
    """Un processus tué dont personne n'a encore lu la fin garde son entrée, à
    l'état Z : il est mort."""
    try:
        return Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[0] != "Z"
    except OSError:
        return False


class Bac:
    """Une machine de Théo neuve : son dépôt, son origine, ses faux."""

    def __init__(self, modele, donnees=()):
        self.d = Path(tempfile.mkdtemp(prefix="bac-", dir=modele.parent))
        self.origine = self.d / "origine.git"
        self.racine = self.d / "home/shallowred"
        self.depot = self.racine / "chess"
        sh("git", "clone", "-q", "--bare", "--shared", str(modele), str(self.origine))
        sh("git", "clone", "-q", "--shared", str(self.origine), str(self.depot))
        (self.d / "bin").mkdir()
        for nom in FAUX:
            lanceur = self.d / "bin" / nom
            lanceur.write_text(f'#!/bin/sh\nexec {sys.executable} {__file__} --faux {nom} "$@"\n')
            lanceur.chmod(0o755)
        self.toolkit("13.2")
        self.pannes()
        jobs = registres(RACINE)
        for run, (gen, parties, positions, job) in jobs.items():
            if gen in donnees and job["role"] == "appris" and job.get("noeuds", "1250") == "1250":
                ecrire_job(self.racine / f"donnees/{gen}/{run}", run, parties, positions)

    def toolkit(self, version):
        lib = self.d / f"cuda-{version}/lib64"
        lib.mkdir(parents=True)
        for nom in ("cudart", "nvrtc", "cublas"):
            (lib / f"lib{nom}.so").write_text("")
        (lib.parent / "version.json").write_text(f'{{\n "cuda" : {{\n  "name" : "CUDA",\n  "version" : "{version}.0"\n }}\n}}\n')

    def pannes(self, **pannes):
        (self.d / "pannes.json").write_text(json.dumps(pannes))

    def lancer(self, *args, **env):
        (self.d / "appels.txt").write_text("")
        (self.d / "telecharges").unlink(missing_ok=True)
        environ = {"PATH": f"{self.d}/bin:/usr/bin:/bin", "HOME": str(self.d / "home"), "LANG": "C.UTF-8",
                   "BAC": str(self.d), "BAC_REGISTRES": str(RACINE), "CUDA_REPLI": str(self.d / "cuda-13.2"),
                   "GIT_AUTHOR_NAME": "bac", "GIT_AUTHOR_EMAIL": "bac@exemple", "GIT_COMMITTER_NAME": "bac",
                   "GIT_COMMITTER_EMAIL": "bac@exemple", **env}
        r = subprocess.run(["bash", str(self.depot / "tools" / SCRIPT), *args], env=environ, text=True,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, start_new_session=True)
        self.code, self.texte = r.returncode, r.stdout
        lignes = (self.d / "appels.txt").read_text(encoding="utf-8").splitlines()
        self.appels = [json.loads(l) for l in lignes]
        return self

    def compte(self, nom, *debut):
        return sum(a[0] == nom and a[1:1 + len(debut)] == list(debut) for a in self.appels)

    def entraines(self):
        return [a[a.index("--sortie") + 1] for a in self.appels if a[0] == "cargo"]

    def pousses(self):
        """Les réseaux sur la branche de l'origine, contrôlés fichier par fichier."""
        r = subprocess.run(["git", "ls-tree", "-r", "-l", BRANCHE, "reseaux/"], cwd=self.origine,
                           capture_output=True, text=True)
        tailles = {l.split("\t")[1]: int(l.split()[3]) for l in r.stdout.splitlines()} if r.returncode == 0 else {}
        noms = sorted({f.split("/")[1].split("-")[0] for f in tailles})
        for nom in noms:
            ident, taille = RESEAUX[nom]
            for suffixe in ("bin", "log.txt", "sortie.txt"):
                assert f"reseaux/{nom}-{ident}.{suffixe}" in tailles, tailles
            assert tailles[f"reseaux/{nom}-{ident}.bin"] == taille, (nom, tailles)
        assert len(tailles) == 3 * len(noms), tailles
        return sorted(noms, key=list(RESEAUX).index)

    def exige(self, condition, quoi):
        if not condition:
            raise AssertionError(f"{quoi}\n--- code {self.code}, la fin de la sortie :\n"
                                 + "\n".join(l for l in self.texte.splitlines() if "superbatch" not in l)[-3000:])

    def sain(self):
        branche = sh("git", "branch", "--show-current", cwd=self.depot)
        self.exige(branche == "main", f"le dépôt n'est pas rendu sur main, mais sur « {branche} »")
        self.exige(not sh("git", "status", "--porcelain", "--untracked-files=no", cwd=self.depot), "le dépôt est modifié")
        for pid in (self.d / "pids").read_text().split() if (self.d / "pids").exists() else ():
            self.exige(not vivant(pid), "le blocage de la veille survit à la séance")

    def fin(self, texte, code=0):
        self.exige(self.code == code, f"code {code} attendu")
        self.exige(texte in self.texte, f"« {texte} » absent")
        self.sain()

    def base(self):
        return (self.racine / "seances/b22/base.txt").read_text().strip()

    def appel(self, nom):
        return next(a for a in self.appels if a[0] == "cargo" and a[a.index("--sortie") + 1] == nom)

    def cotes(self, nom):
        return sorted(p.name for p in (self.depot / "tools/nnue-train").glob(f"{nom}.*-*") if p.is_dir())

    def sur_main(self, fichier, avant, apres):
        """Un commit de plus sur le `main` de l'origine."""
        clone = Path(tempfile.mkdtemp(dir=self.d))
        sh("git", "clone", "-q", "--shared", str(self.origine), str(clone))
        texte = (clone / fichier).read_text(encoding="utf-8")
        assert avant in texte, (fichier, avant)
        (clone / fichier).write_text(texte.replace(avant, apres, 1), encoding="utf-8")
        sh("git", "-c", "user.name=bac", "-c", "user.email=bac@exemple", "commit", "-qam", "main avance", cwd=clone)
        sh("git", "push", "-q", "origin", "HEAD:main", cwd=clone)


def rien_lance(b, code=1):
    b.exige(b.code == code, f"code {code} attendu")
    b.exige(not b.entraines() and not b.compte("gh", "run"), "quelque chose a été lancé")
    b.exige(not b.pousses(), "un réseau a été poussé")


def nominal(modele):
    """L'essai des trois depuis une machine vide, puis une nuit par réseau, `main` avançant entre deux."""
    b = Bac(modele).lancer("essai")
    b.fin("ESSAI RÉUSSI")
    b.exige(b.compte("gh", "run") == 270 and f"ok      {S} : 1080 fichiers .vf" in b.texte, "270 jobs, 1080 fichiers")
    b.exige(b.entraines() == [f"essai-{n}" for n in RESEAUX] and not b.pousses(), "les trois essais, rien d'autre")
    b.exige(b.compte("systemd-inhibit") == 1 and not b.compte("systemctl"), "la veille bloquée, jamais demandée")
    b.exige(f"un premier superlot en 88 s : {B} en ~8 h 30 min (~8 h 42 attendues" in b.texte, "la durée annoncée")
    b.exige("la séance : ~25 h 31 min d'entraînement en tout" in b.texte, "la durée de la séance")
    depart = sh("git", "rev-parse", "main", cwd=b.origine)
    b.exige(b.base() == depart, "le commit de la séance gardé")
    etapes = re.findall(r"--etape '?([^' ]+)'?", ETAPES_DE.read_text(encoding="utf-8").split("\n")[1])
    jobs = registres(RACINE)
    dossiers = [str(b.racine / f"donnees/{g}/{r}") for g in ("b24", "b23") for r in sorted(jobs, key=int)
                if jobs[r][0] == g and jobs[r][3]["role"] == "appris" and jobs[r][3].get("noeuds", "1250") == "1250"]
    # Les dossiers dans l'ordre de n10r16h512g, relu dans sa sortie réelle.
    reels = re.findall(r"donnees/(b2[34]/\d+)", REFERENCE.read_text(encoding="utf-8").split("\n")[1])
    b.exige([d.split("donnees/")[1] for d in dossiers] == reels, "l'ordre de n10r16h512g")
    for i, nom in enumerate(RESEAUX):
        b.lancer("nuit", "veille").fin(f"FIN : ok — {nom} sur")
        b.exige(not b.compte("gh", "run") and b.entraines() == [f"essai-{nom}", nom], "un seul réseau par nuit")
        b.exige(b.pousses() == list(RESEAUX)[:i + 1] and b.compte("systemctl", "suspend") == 1, "poussé, puis la veille")
        vrai = b.appel(nom)
        b.exige(len(etapes) == 4 and [vrai[j + 1] for j, x in enumerate(vrai) if x == "--etape"] == etapes, "les étapes de e125te")
        b.exige(vrai[vrai.index("--sortie") + 2:] == dossiers, "les 270 dossiers, dans l'ordre")
        b.exige(("LA SÉANCE EST FINIE" in b.texte) == (i == 2), "la fin dite à la troisième nuit seulement")
        arbre = b.racine / f"seances/b22/arbre-{nom}"
        b.exige(sh("git", "rev-parse", "HEAD", cwd=arbre) == depart, "l'arbre au commit de la séance")
        # `main` avance, et l'entraîneur avec : la nuit d'après n'en sait rien.
        b.sur_main("tools/nnue-train/src/main.rs", "Entraîne le réseau", "Entraîne le réseau,")
    b.exige(int(sh("git", "rev-list", "--count", BRANCHE, "--", "reseaux", cwd=b.origine)) >= 3, "un commit par réseau")
    b.lancer("nuit", "veille").fin("rien à refaire")
    b.exige(not b.entraines() and not b.compte("gh", "run") and not b.compte("systemctl"), "la relance ne fait rien")


def seul(modele):
    """Un réseau nommé, puis `tout` : il ne refait pas celui qui est poussé."""
    b = Bac(modele, ("b23", "b24")).lancer("large")
    b.fin(f"FIN : ok — {L} sur")
    b.exige(b.entraines() == [f"essai-{L}", L] and b.pousses() == [L], "le large seul")
    b.lancer("tout", "veille").fin("LA SÉANCE EST FINIE")
    b.exige(b.entraines() == [f"essai-{B}", f"essai-{S}", B, S] and b.pousses() == [B, L, S], "les deux autres")
    b.exige(b.compte("systemctl", "suspend") == 1, "la veille à la fin")


def panne(modele):
    """L'entraîneur tombe sur le large, en `tout` : les sorties sont poussées quand même, et la nuit d'après refait le large."""
    b = Bac(modele, ("b23", "b24"))
    b.pannes(panne=[L, 300])
    b.lancer("tout").fin("FIN : ÉCHEC", 1)
    b.exige(b.pousses() == [B, S] and len(b.cotes(L)) == 1, "les deux autres poussés, le large mis de côté")
    b.exige(len(list((b.depot / "tools/nnue-train" / b.cotes(L)[0]).iterdir())) == 30, "ses points gardés")
    b.pannes()
    b.lancer("nuit").fin("LA SÉANCE EST FINIE")
    b.exige(b.entraines() == [f"essai-{L}", L] and b.pousses() == [B, L, S] and len(b.cotes(L)) == 1, "le large seul refait")


def coupure(modele):
    """La machine s'éteint en plein entraînement ; la relance met de côté et refait."""
    b = Bac(modele, ("b23", "b24"))
    b.pannes(coupure=[B, 300])
    b.lancer("nuit", "veille")
    b.exige(b.code != 0 and not b.pousses() and not b.compte("systemctl"), "coupé, rien de poussé")
    b.pannes()
    b.lancer("nuit", "veille").fin("FIN : ok")
    b.exige(b.pousses() == [B] and "interrompu" in b.cotes(B)[0] and b.compte("systemctl", "suspend") == 1, "refait")


def telechargement(modele):
    """Les données de B-0023 parties : le quarantième téléchargement s'interrompt ; la relance reprend à lui."""
    b = Bac(modele, ("b24",))
    b.pannes(telechargement=40)
    b.lancer("essai").fin("a échoué — relancer reprend", 1)
    b.exige(b.compte("gh", "run") == 40 and not b.entraines(), "arrêté au quarantième")
    b.pannes()
    b.lancer("essai").fin("ESSAI RÉUSSI")
    b.exige(b.compte("gh", "run") == 40, "les 79 de B-0023, repris au quarantième")


def refus(modele):
    """Une recette mal passée au vrai, puis une taille fausse à l'essai de chaque réseau."""
    b = Bac(modele, ("b23", "b24"))
    b.pannes(recette=B)
    b.lancer("nuit").fin("la recette imprimée n'a pas la ligne", 1)
    b.exige(not b.pousses() and "refuse" in b.cotes(B)[0], "refusé, mis de côté")
    for fautif, (_, taille) in RESEAUX.items():
        b.pannes(taille=f"essai-{fautif}")
        b.lancer("tout", "veille").fin("aucun réseau n'a été lancé", 1)
        b.exige(f"octets, {taille} attendus" in b.texte and not set(RESEAUX) & set(b.entraines()), "l'essai refusé arrête tout")
        b.exige(not b.compte("systemctl"), "la veille jamais demandée")
    b.lancer("essai").fin("ESSAI ÉCHOUÉ", 1)
    b.exige(len(b.entraines()) == 3, "les trois essais se font quand même")
    b.pannes()
    b.lancer("nuit").fin("FIN : ok")
    b.exige(b.pousses() == [B], "refait et poussé")


def push(modele):
    """L'origine refuse la branche : commitée en local ; la nuit d'après la pousse, puis entraîne le suivant."""
    b = Bac(modele, ("b23", "b24"))
    crochet = b.origine / "hooks/pre-receive"
    crochet.write_text("#!/bin/sh\nexit 1\n")
    crochet.chmod(0o755)
    b.lancer("nuit").fin("ÉCHEC du push", 1)
    b.exige([a[1] for a in b.appels if a[0] == "sleep"][-4:] == ["30", "60", "90", "120"], "quatre essais")
    b.exige(not b.pousses(), "rien sur l'origine")
    crochet.unlink()
    b.lancer("nuit").fin(f"FIN : ok — {B} {L} sur")
    b.exige(b.entraines() == [f"essai-{L}", L] and b.pousses() == [B, L], "poussé sans réentraîner, puis le large")


def avant(modele):
    """Ce qui se refuse avant de rien lancer."""
    b = Bac(modele, ("b23", "b24"))
    for args in ([], ["autre"], ["nuit", "autre"]):
        rien_lance(b.lancer(*args), 2)
    for faute, texte in (("gh_deconnecte", "ÉCHEC   gh, connecté"), ("disque_plein", "pas assez de place")):
        b.pannes(**{faute: True})
        rien_lance(b.lancer("nuit"))
        b.fin(texte, 1)
    b.pannes()
    suivi = b.depot / "README.md"
    texte = suivi.read_text(encoding="utf-8")
    suivi.write_text(texte + "modifié\n", encoding="utf-8")
    rien_lance(b.lancer("nuit"))
    b.exige("ÉCHEC   le dépôt, sans fichier suivi modifié" in b.texte, "le fichier modifié refusé")
    suivi.write_text(texte, encoding="utf-8")
    # Un toolkit 13.4 à côté du 13.2 cède la place ; seul, il est refusé.
    b.toolkit("13.4")
    b.lancer("essai", CUDA_PATH=str(b.d / "cuda-13.4")).fin("plus récent que le pilote", 0)
    shutil.move(b.d / "cuda-13.2", b.d / "ailleurs")
    rien_lance(b.lancer("nuit", CUDA_PATH=str(b.d / "cuda-13.4")))
    b.fin("ÉCHEC   le toolkit de CUDA (1304) pas plus récent que le pilote (1302)", 1)
    shutil.move(b.d / "ailleurs", b.d / "cuda-13.2")
    # Un commit de séance qui n'est pas dans `main` se refuse ; effacé, la
    # séance repart du `main` du jour, dont une autre architecture se refuse.
    epingle = b.racine / "seances/b22/base.txt"
    epingle.write_text("0" * 40 + "\n")
    rien_lance(b.lancer("nuit"))
    b.fin("ÉCHEC   le commit de la séance", 1)
    epingle.unlink()
    b.sur_main("engine/src/nnue.rs", "\n    layers: None,\n};", "\n    layers: Some(Layers { l1: 16, l2: 32 }),\n};")
    rien_lance(b.lancer("nuit"))
    b.fin("ÉCHEC   son architecture", 1)
    b.exige(not epingle.exists(), "un commit refusé n'est pas gardé")
    b.sur_main("engine/src/nnue.rs", "\n    layers: Some(Layers { l1: 16, l2: 32 }),\n};", "\n    layers: None,\n};")
    # Un job de moins au registre, puis un autre script.
    b.sur_main("tools/b24-jobs.tsv", "49604802912\t16942010097\t1\tappris", "49604802912\t16942010097\t1\ttenu")
    rien_lance(b.lancer("nuit"))
    b.fin("269 jobs et", 1)
    b.sur_main("tools/b24-jobs.tsv", "49604802912\t16942010097\t1\ttenu", "49604802912\t16942010097\t1\tappris")
    b.sur_main(f"tools/{SCRIPT}", "ETAPES=(18:", "ETAPES=(17:")
    rien_lance(b.lancer("nuit"))
    b.fin("ARRÊT : main apporte une autre version", 1)
    rien_lance(b.lancer("nuit"))
    b.fin("ÉCHEC   la recette du script", 1)


SCENARIOS = [nominal, seul, panne, coupure, telechargement, refus, push, avant]


def main():
    choisis = [s for s in SCENARIOS if not sys.argv[1:] or s.__name__ in sys.argv[1:]]
    with tempfile.TemporaryDirectory(prefix="seance-") as tmp:
        # Le `main` du bac : celui d'ici, le script tel qu'il est sur le disque,
        # allégé de ce que la séance ne lit pas.
        modele = Path(tmp) / "modele"
        sh("git", "clone", "-q", "--shared", "--no-checkout", str(RACINE), str(modele))
        sh("git", "update-ref", "refs/heads/main", sh("git", "rev-parse", "HEAD", cwd=RACINE), cwd=modele)
        sh("git", "symbolic-ref", "HEAD", "refs/heads/main", cwd=modele)
        sh("git", "read-tree", "HEAD", cwd=modele)
        sh("git", "rm", "-rq", "--cached", "reseaux", "ui", "memory", cwd=modele)
        sh("git", "checkout-index", "-a", cwd=modele)
        shutil.copy(os.environ.get("BAC_SCRIPT", RACINE / "tools" / SCRIPT), modele / "tools" / SCRIPT)
        sh("git", "add", f"tools/{SCRIPT}", cwd=modele)
        sh("git", "-c", "user.name=bac", "-c", "user.email=bac@exemple", "commit", "-qm", "le main du bac", cwd=modele)
        with ThreadPoolExecutor(3) as fils:
            resultats = [(s, fils.submit(s, modele)) for s in choisis]
            echecs = 0
            for scenario, resultat in resultats:
                try:
                    resultat.result()
                    print(f"ok     {scenario.__name__:15} {scenario.__doc__}", flush=True)
                except Exception as e:  # noqa: BLE001 — chaque scénario rend son échec, les autres continuent
                    echecs += 1
                    print(f"ÉCHEC  {scenario.__name__:15} {type(e).__name__} : {e}", flush=True)
    print(f"{len(choisis) - echecs} scénarios sur {len(choisis)}")
    return 1 if echecs else 0


if __name__ == "__main__":
    if sys.argv[1:2] == ["--faux"]:
        sys.exit(jouer_le_faux(sys.argv[2], sys.argv[3:]))
    sys.exit(main())
