"""rejeu.py <dossier de sonde-ecran2> <dossier des binaires> <profondeur> <sortie> <nom>... : chaque binaire rejoue trente parties de corpus-t0134.pgn, une par tâche, quatre de front ; ce qui est déjà rendu ne se rejoue pas."""
import json, os, re, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
q, bins, prof, out, *noms = sys.argv[1:]
os.makedirs(out, exist_ok=True)
blocs = re.split(r"\n(?=\[Event )", open(f"{q}/corpus-t0134.pgn").read())[:30]
d = tempfile.mkdtemp(dir=out)
ordre = sorted(range(len(blocs)), key=lambda i: -len(blocs[i]))
for i, b in enumerate(blocs):
    open(f"{d}/{i}.pgn", "w").write(b)
def jouer(nom, i):
    s = f"{d}/{nom}.{i}.jsonl"
    subprocess.run([sys.executable, f"{q}/rejouer.py", f"{d}/{i}.pgn", prof, s, f"{bins}/{nom}"], check=True)
    return [dict(json.loads(l), partie=i) for l in open(s)]
with ThreadPoolExecutor(4) as pool:
    lots = [(n, {i: pool.submit(jouer, n, i) for i in ordre}) for n in noms if not os.path.exists(f"{out}/{n}.jsonl")]
    for n, taches in lots:
        lignes = [x for i in range(len(blocs)) for x in taches[i].result()]
        open(f"{out}/{n}.part", "w").write("".join(json.dumps(x) + "\n" for x in lignes))
        os.rename(f"{out}/{n}.part", f"{out}/{n}.jsonl")
        print(n, len(lignes), "positions", sum(x["noeuds"] for x in lignes), "noeuds", flush=True)
