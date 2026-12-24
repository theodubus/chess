#!/usr/bin/env python3
"""SONDE JETABLE de T-0140 — la trace de l'allocation à 180+2, sur un runner.

`match.yml` lance ce fichier après le match quand `sonde : oui` et que le candidat le porte. Il ignore
le journal du match, qui n'est que de deux parties : il bâtit `alloc-probe` (la sonde de T-0122) au jeu
d'instructions des matchs, en joue une par cœur sauf un, chacune à partir d'une ouverture tirée du numéro
du run, et s'arrête à l'heure dite. Tous les coups écrits se gardent, partie finie ou non.

La trace sort par le journal du job, le seul artefact qu'une session relève : du JSON par lignes, `norm`
réduite à sa dernière itération, compressé en xz puis en base64, entre deux bornes. `extraire` la relit :

    python3 tools/sonde-candidat.py extraire <journal du job> <sortie.jsonl>
"""
import base64
import json
import lzma
import os
import re
import subprocess
import sys
import tempfile
import time

RACINE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BASE_MS = os.environ.get("SONDE_BASE_MS", "180000")
INC_MS = os.environ.get("SONDE_INC_MS", "2000")
MINUTES = float(os.environ.get("SONDE_MINUTES", "180"))
MULT = os.environ.get("SONDE_MULT", "6")
HASH = "64"
DEBUT, FIN = "TRACE-T0140 DEBUT", "TRACE-T0140 FIN"
LARGEUR = 1000


def compacte(ligne):
    """Une ligne de la sonde, `norm` réduite à sa dernière itération ; None si elle est tronquée."""
    try:
        coup = json.loads(ligne)
    except json.JSONDecodeError:
        return None
    coup["norm"] = coup["norm"][-1:]
    return json.dumps(coup, separators=(",", ":"))


def jouer():
    debut = time.time()
    env = dict(os.environ, RUSTFLAGS="-C target-cpu=x86-64-v3")
    subprocess.run(["cargo", "build", "--release", "--bin", "alloc-probe"], cwd=RACINE, env=env, check=True)
    sonde = os.path.join(os.environ.get("CARGO_TARGET_DIR", os.path.join(RACINE, "target")), "release", "alloc-probe")
    livre = os.path.join(RACINE, "tools", "book.epd")
    ouvertures = sum(1 for _ in open(livre, encoding="utf-8"))
    run = int(os.environ.get("GITHUB_RUN_ID", "1"))
    fils = max(1, (os.cpu_count() or 2) - 1)
    dossier = tempfile.mkdtemp()
    jeux = []
    for i in range(fils):
        premiere = (run * 7919 + i * (ouvertures // fils)) % ouvertures
        sortie, erreurs = os.path.join(dossier, f"{i}.jsonl"), os.path.join(dossier, f"{i}.err")
        commande = [sonde, "100", BASE_MS, INC_MS, str(premiere), livre, sortie, MULT, HASH]
        jeux.append((subprocess.Popen(commande, stderr=open(erreurs, "w")), premiere, sortie, erreurs))
    print(f"{fils} parties à la fois, {BASE_MS}+{INC_MS} ms, {MULT} budgets, {MINUTES:.0f} min, "
          f"ouvertures {[j[1] for j in jeux]}", flush=True)
    while time.time() - debut < 60 * MINUTES and any(j[0].poll() is None for j in jeux):
        time.sleep(5)
    for processus, *_ in jeux:
        if processus.poll() is None:
            processus.terminate()
        processus.wait()
    lignes = []
    for _, premiere, sortie, erreurs in jeux:
        coups = [c for c in map(compacte, open(sortie, encoding="utf-8")) if c]
        lignes += coups
        print(f"depuis {premiere} : {len(coups)} coups ; {open(erreurs).read().strip().replace(chr(10), ' ; ')}")
    trace = base64.b64encode(lzma.compress("\n".join(lignes).encode(), preset=9)).decode()
    print(f"{len(lignes)} coups, {len(trace)} caractères")
    print(DEBUT)
    for i in range(0, len(trace), LARGEUR):
        print(trace[i:i + LARGEUR])
    print(FIN, flush=True)


def extraire(journal, sortie):
    texte = re.sub(r"(?m)^\S+Z ", "", open(journal, encoding="utf-8").read())
    corps = texte[texte.rindex(DEBUT) + len(DEBUT):texte.rindex(FIN)]
    lignes = lzma.decompress(base64.b64decode("".join(corps.split()))).decode()
    with open(sortie, "w", encoding="utf-8") as f:
        f.write(lignes + "\n")
    print(f"{lignes.count(chr(10)) + 1} coups dans {sortie}")


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "extraire":
        extraire(sys.argv[2], sys.argv[3])
    else:
        jouer()
