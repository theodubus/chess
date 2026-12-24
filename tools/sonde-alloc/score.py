#!/usr/bin/env python3
"""score.py : T-0125, la première forme de Reckless (stabilité du score) simulée sur la trace de T-0122.

La douce de la classe de stabilité du coup se multiplie par
`max(haut - pente * s, bas)`, s = itérations de suite dont le score est à moins
de 12 de la moyenne glissante (Reckless 8d7d1dd). Deux formes :
- `reckless` : ses trois constantes, l'échelle seule recalée au temps moyen du jour ;
- `apprise`  : la douce proportionnelle à P(changement | classe du coup, s nul ou non), apprise.
Le gain se lit en plis d'accord avec l'oracle, à temps ramené égal, sur la moitié qui n'a pas servi.
"""
import math, random, sys, os
from collections import defaultdict
from multiprocessing import Pool
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import analyser as A

def prepare(c):
    """Par itération : la classe du coup et la stabilité du score, calculées une fois."""
    ext, moy, s, out = c["ext"], None, 0, []
    for i, it in enumerate(ext):
        cp = it[3]
        moy = cp if moy is None else int((moy + cp) / 2)
        s = s + 1 if abs(cp - moy) < 12 else 0
        out.append((A.CLASSES.index(A.classe(ext, i)), s))
    c["etat"] = out
    return c

def simuler(c, douce, m=1.0):
    ext, b = c["ext"], c["budget"] * m
    dure = max(1, min(A.DURE * b, c["remaining"] - 50))
    dernier, t = None, 0
    for i, it in enumerate(ext):
        if dernier is not None and t >= min(dure, b * douce(*c["etat"][dernier])):
            return dernier, t
        if it[1] > dure:
            return dernier, dure
        dernier, t = i, it[1]
    if abs(ext[-1][3]) > A.MATE or t >= min(dure, b * douce(*c["etat"][dernier])):
        return dernier, t
    return dernier, dure

JOUR = [A.DU_JOUR[k] for k in A.CLASSES]
def jour(k, s): return JOUR[k]
def forme(e, haut, pente, bas): return lambda k, s: e * JOUR[k] * max(haut - pente * s, bas)
def table(e, t): return lambda k, s: e * t[k][min(s, 2)]

def evaluer(coups, douce, m=1.0):
    a = t = 0
    for c in coups:
        i, d = simuler(c, douce, m)
        a += i is not None and c["ext"][i][2] == c["ext"][-1][2]; t += d
    return a / len(coups), t / sum(c["budget"] for c in coups)

def caler(coups, fabrique):
    cible, lo, hi = evaluer(coups, jour)[1], 0.05, 40.0
    for _ in range(30):
        e = (lo * hi) ** 0.5
        if evaluer(coups, fabrique(e))[1] > cible: hi = e
        else: lo = e
    return lo

def gain(coups, douce):
    a, t = evaluer(coups, douce); a0, t0 = evaluer(coups, jour)
    courbe = [evaluer(coups, jour, m) for m in (0.5, 0.71, 0.84, 1.0, 1.19, 1.41, 2.0)]
    def temps(x):
        for (x0, y0), (x1, y1) in zip(courbe, courbe[1:]):
            if x0 <= x <= x1 and x1 > x0: return y0 * (y1 / y0) ** ((x - x0) / (x1 - x0))
    te, te0 = temps(a), temps(a0)
    return A.PLIS_PAR_DOUBLEMENT * math.log2((te / t) / (te0 / t0)) if te and te0 else None

def apprendre(coups):
    n = defaultdict(lambda: [1, 2])
    for c in coups:
        for i in range(len(c["ext"]) - 1):
            k, s = c["etat"][i]; v = n[k, min(s, 2)]
            v[1] += 1; v[0] += c["ext"][i + 1][2] != c["ext"][i][2]
    return [[n[k, q][0] / n[k, q][1] for q in range(3)] for k in range(4)], {kq: v[1] for kq, v in n.items()}

COUPS = [prepare(c) for c in A.charger(sys.argv[1:] or [os.path.join(os.path.dirname(os.path.abspath(__file__)), "trace.jsonl")])]
def moities(graine):
    ids = sorted({c["game"] for c in COUPS}); random.Random(graine).shuffle(ids); m = set(ids[: len(ids) // 2])
    return [c for c in COUPS if c["game"] in m], [c for c in COUPS if c["game"] not in m]

def essai(args):
    """Une coupe en deux moitiés : apprendre sur l'une, lire sur l'autre, dans les deux sens."""
    nom, graine = args; out = []
    for app, lire in (lambda a, b: ((a, b), (b, a)))(*moities(graine)):
        if nom == "apprise":
            t = apprendre(app)[0]; f = lambda e, t=t: table(e, t)
        else:
            f = {"reckless": lambda e: forme(e, 1.2664, 0.0416, 0.8642), "forte": lambda e: forme(e, 1.6, 0.15, 0.7)}[nom]
        out.append(gain(lire, f(caler(app, f))))
    return nom, out

N = int(os.environ.get("N", "20"))
if __name__ == "__main__":
    t, n = apprendre(COUPS)
    print(len(COUPS), "coups ; P(changement) par classe du coup, s = 0, 1, 2 et plus :")
    for k, nom in enumerate(A.CLASSES): print(f"  {nom:18}", "  ".join(f"{100*t[k][q]:5.1f} % ({n[k,q]})" for q in range(3)))
    with Pool(2) as p: res = p.map(essai, [(nom, g) for nom in ("reckless", "forte", "apprise") for g in range(N)], chunksize=1)
    for nom in ("reckless", "forte", "apprise"):
        v = sorted(x for m, o in res if m == nom for x in o if x is not None)
        print(f"{nom:9} {len(v)} lectures : médiane {v[len(v)//2]:+.3f} pli, de {v[1]:+.3f} à {v[-2]:+.3f}")
