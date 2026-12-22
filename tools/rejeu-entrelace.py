"""Rejeu ENTRELACÉ : plusieurs binaires au même arbre, alternés à chaque position.

    python3 tools/rejeu-entrelace.py corpus.pgn PROFONDEUR TOURS [Hash=256 ...] nom:binaire nom:binaire ...

`rejeu.py` compare des passes de plusieurs secondes : un conteneur partagé y
change de régime entre deux passes, et le bruit couvre un effet d'un ou deux
pour cent. Ici, chaque binaire garde son processus et sa table ; à chaque
position du corpus, tous la cherchent l'un après l'autre, dans un ordre tiré au
sort, à quelques millisecondes d'écart. Le temps d'une position est la MÉDIANE
de ses tours, celui d'un binaire la somme de ces médianes : un à-coup n'y pèse
rien. L'intervalle rééchantillonne les tours. Le premier binaire est la base ;
en repasser une copie sous un autre nom donne le témoin A/A. Un argument
`Option=valeur` règle une option UCI de tous les moteurs. Refuse des arbres
différents. La dernière ligne dit ce que chaque processus a obtenu de grandes
pages : un écart de temps entre deux binaires peut n'être que cela.
"""
import random
import re
import subprocess
import sys
import time


def lire_corpus(chemin):
    parties = []
    for bloc in re.split(r"\n(?=\[Event )", open(chemin, encoding="utf-8").read()):
        fen = re.search(r'\[FEN "([^"]+)"\]', bloc)
        corps = re.sub(r"\{[^}]*\}", " ", bloc.split("\n\n", 1)[-1])
        coups = [t for t in corps.split() if re.fullmatch(r"[a-h][1-8][a-h][1-8][qrbn]?", t)]
        if coups:
            parties.append((fen.group(1) if fen else None, coups))
    return parties


class Moteur:
    def __init__(self, nom, binaire):
        self.nom = nom
        self.p = subprocess.Popen([binaire], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
        self.dit("uci", "uciok")

    def dit(self, ligne, attendu=None):
        self.p.stdin.write(ligne + "\n")
        self.p.stdin.flush()
        noeuds = None
        while attendu:
            recu = self.p.stdout.readline()
            if not recu:
                raise RuntimeError(f"{self.nom} s'est tu")
            if recu.startswith("info") and " nodes " in recu:
                noeuds = int(recu.split(" nodes ")[1].split()[0])
            if recu.startswith(attendu):
                return noeuds


def grandes_pages(pid):
    """Les pages de 2 Mo qu'un processus a obtenues, en Mo ; None hors de Linux."""
    try:
        with open(f"/proc/{pid}/smaps_rollup", encoding="ascii") as f:
            return sum(int(ligne.split()[1]) for ligne in f if ligne.startswith("AnonHugePages:")) // 1024
    except OSError:
        return None


def mediane(v):
    v = sorted(v)
    m = len(v) // 2
    return v[m] if len(v) % 2 else (v[m - 1] + v[m]) / 2


def main():
    corpus, profondeur, tours = lire_corpus(sys.argv[1]), sys.argv[2], int(sys.argv[3])
    options = [a.split("=", 1) for a in sys.argv[4:] if re.match(r"\w+=", a)]
    moteurs = [Moteur(*a.split(":", 1)) for a in sys.argv[4:] if not re.match(r"\w+=", a)]
    for m in moteurs:
        for option, valeur in options:
            m.dit(f"setoption name {option} value {valeur}")
        m.dit("isready", "readyok")
    tirage = random.Random(20261222)
    temps = {m.nom: [] for m in moteurs}  # [tour][position]
    for tour in range(tours + 1):  # le tour 0 chauffe, et ne compte pas
        for m in moteurs:
            temps[m.nom].append([])
        for fen, coups in corpus:
            for m in moteurs:
                m.dit("ucinewgame")
                m.dit("isready", "readyok")
            base = f"position fen {fen}" if fen else "position startpos"
            for i in range(len(coups)):
                position = base + (" moves " + " ".join(coups[:i]) if i else "")
                vus = set()
                for m in tirage.sample(moteurs, len(moteurs)):
                    m.dit(position)
                    debut = time.perf_counter()
                    vus.add(m.dit(f"go depth {profondeur}", "bestmove"))
                    temps[m.nom][-1].append(time.perf_counter() - debut)
                if len(vus) > 1:
                    sys.exit(f"arbres différents : {vus} nœuds sur {position}")
    pages = {m.nom: grandes_pages(m.p.pid) for m in moteurs}
    for m in moteurs:
        m.dit("quit")
        temps[m.nom] = temps[m.nom][1:]
    noms = [m.nom for m in moteurs]
    positions = range(len(temps[noms[0]][0]))

    def total(nom, choix):
        return sum(mediane([temps[nom][t][p] for t in choix]) for p in positions)

    tous = range(tours)
    t0 = total(noms[0], tous)
    print(f"{len(positions)} positions, {tours} tours, {t0:.2f} s par passe de {noms[0]}")
    tirages = [[tirage.randrange(tours) for _ in tous] for _ in range(400)]
    bases = [total(noms[0], c) for c in tirages]
    for nom in noms[1:]:
        r = sorted(total(nom, c) / b for c, b in zip(tirages, bases))
        gagnes = sum(sum(temps[nom][t]) < sum(temps[noms[0]][t]) for t in tous)
        print(f"{nom:10} × {total(nom, tous) / t0:.4f} du temps, IC à 95 % × {r[10]:.4f} à × {r[389]:.4f} ; "
              f"plus rapide sur {gagnes} tours sur {tours}")
    if None not in pages.values():
        print("grandes pages : " + ", ".join(f"{nom} {mo} Mo" for nom, mo in pages.items()))


if __name__ == "__main__":
    main()
