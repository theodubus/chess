#!/usr/bin/env python3
"""T-0125 : les facteurs de Reckless et la part des nœuds, sur la pendule ENCHAÎNÉE du jour (T-0149).

    facteurs_pendule.py <trace 8+0,08> <trace 3+2> [coupes]

La douce de la classe se multiplie par échelle × score(s) × effort(e) × chute(c). Le budget du coup suivant se
recalcule sur ce que la politique a laissé : dépenser plus ici affame plus loin. Une politique se choisit sur une
moitié des parties des deux traces et se lit sur l'autre. L'unité : le doublement du temps, 4,51 points d'accord à
8+0,08 et 2,49 à 3+2 (J-2026-12-24-AF).
"""
import json, lzma, math, random, sys, time
from collections import Counter, defaultdict
from multiprocessing import Pool

DOUCES = (1.825, 0.885, 0.513, 0.257)
DUR, PLAFOND, D, PART = 4.0, 0.5, 15, 1.0
MATE = 20_000
PAR_DOUBLEMENT = (4.51, 2.49)

SCORE = {"-": None, "reckless": (1.2664, 0.0416, 0.8642), "forte": (1.6, 0.15, 0.7)}
EFFORT = {"-": None, "reckless": (3.1838, 2.6554, 0.546), "obsidian": (2.771, 1.7, 0.0), "douce": (1.8, 1.0, 0.7), "faible": (1.4, 0.5, 0.8)}
CHUTE = {"-": None, "reckless": (0.7426, 0.0480, 0.7214, 1.4031)}
ECHELLES = (0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.25, 1.4)
GRILLE = [(a, b, c, e) for a in SCORE for b in EFFORT for c in CHUTE for e in ECHELLES]
JOUR = ("-", "-", "-", 1.0)


def ouvrir(chemin):
    camps = defaultdict(list)
    for l in lzma.open(chemin, "rt"):
        try: c = json.loads(l)
        except json.JSONDecodeError: continue
        if c["ext"]: camps[c["game"], c["side"]].append(c)
    for v in camps.values():
        v.sort(key=lambda c: c["ply"]); avant = None
        for c in v:
            ext, moy, s, k, etat = c["ext"], None, 0, 0, []
            for i, it in enumerate(ext):
                cp = it[3]; moy = cp if moy is None else int((moy + cp) / 2)
                s = s + 1 if abs(cp - moy) < 12 else 0
                k = k + 1 if i and ext[i - 1][2] == it[2] else 1
                cl = 0 if k == 1 else 1 if k <= 3 else 2 if k <= 6 else 3
                etat.append((cl, s, it[5] / 1000, 0 if avant is None else avant - cp))
            c["etat"] = etat
            avant = (c["norm"][-1] if c.get("norm") else ext[-1])[3]
    un = next(v for v in camps.values() if len(v) > 1)
    return camps, un[1]["remaining"] - un[0]["remaining"] + un[0]["used"]


def multiplicateurs(p, etat):
    a, b, c = SCORE[p[0]], EFFORT[p[1]], CHUTE[p[2]]; out = []
    for cl, s, e, ch in etat:
        f = p[3] * DOUCES[cl]
        if a: f *= max(a[0] - a[1] * s, a[2])
        if b: f *= max(b[0] - b[1] * e, b[2])
        if c: f *= min(max(c[0] + c[1] * ch, c[2]), c[3])
        out.append(f)
    return out


def jouer(coups, inc, p):
    r, acc, bas, dep = coups[0]["remaining"], 0, 1e9, 0
    for c in coups:
        ext = c["ext"]; f = multiplicateurs(p, c["etat"])
        b = max(1, min(r / D + PART * inc, max(1, r - 50)))
        dure = max(1, min(DUR * b, PLAFOND * r, r - 50)); last, t = None, 0
        for i, it in enumerate(ext):
            if last is not None and t >= min(dure, b * f[last]): break
            if it[1] > dure: t = dure; break
            last, t = i, it[1]
        else:
            if not (abs(ext[-1][3]) > MATE or t >= min(dure, b * f[last])): t = dure
        acc += last is not None and ext[last][2] == ext[-1][2]
        r -= t; dep += t; bas = min(bas, r / inc); r += inc
    return acc, bas, dep


TRACES = []
def un(p):
    return p, [{g: [jouer(camps[g, c], inc, p) for c in "wb" if (g, c) in camps] for g in parties} for camps, inc, parties in TRACES]


if __name__ == "__main__":
    t0 = time.time()
    for ch in sys.argv[1:3]:
        camps, inc = ouvrir(ch); TRACES.append((camps, inc, sorted({g for g, _ in camps})))
    coupes = int(sys.argv[3]) if len(sys.argv) > 3 else 100
    with Pool(int(sys.argv[4]) if len(sys.argv) > 4 else 4) as pool: res = dict(pool.map(un, GRILLE, chunksize=4))
    n = [{g: sum(len(camps[g, c]) for c in "wb" if (g, c) in camps) for g in parties} for camps, _, parties in TRACES]
    acc = {p: [{g: sum(x[0] for x in v) for g, v in d.items()} for d in r] for p, r in res.items()}

    def gain(p, ens):
        pts = [100 * sum(acc[p][k][g] - acc[JOUR][k][g] for g in e) / sum(n[k][g] for g in e) for k, e in enumerate(ens)]
        return sum(x / u for x, u in zip(pts, PAR_DOUBLEMENT)) / 2, pts

    tout = [t[2] for t in TRACES]
    dep0 = [sum(x[2] for v in d.values() for x in v) for d in res[JOUR]]
    def ligne(p):
        g, pts = gain(p, tout)
        dep = [sum(x[2] for v in d.values() for x in v) / z for d, z in zip(res[p], dep0)]
        bas = [min(x[1] for v in d.values() for x in v) for d in res[p]]
        print(f"  {'/'.join(map(str, p)):32} | {g:+.3f} | {pts[0]:+.2f} ; {pts[1]:+.2f} | × {dep[0]:.2f} ; {dep[1]:.2f} | {bas[0]:.1f} ; {bas[1]:.1f}")
    print("score/effort/chute/échelle | doublements | points 8+0,08 ; 3+2 | temps | pendule la plus basse, en incréments")
    for p in sorted(GRILLE, key=lambda q: -gain(q, tout)[0])[:15] + [JOUR]: ligne(p)
    print("chaque facteur seul, à sa meilleure échelle :")
    for a, b, c in [(a, "-", "-") for a in SCORE] + [("-", b, "-") for b in EFFORT if b != "-"] + [("-", "-", "reckless")]:
        ligne(max(((a, b, c, e) for e in ECHELLES), key=lambda q: gain(q, tout)[0]))
    familles = {"tout": GRILLE, "score seul": [p for p in GRILLE if p[1] == p[2] == "-"],
                "effort seul": [p for p in GRILLE if p[0] == p[2] == "-"], "échelle seule": [p for p in GRILLE if p[:3] == ("-",) * 3]}
    for nom, fam in familles.items():
        rng, lus, choix = random.Random(20261226), [], Counter()
        for _ in range(coupes):
            a, b = [], []
            for *_, parties in TRACES:
                m = parties[:]; rng.shuffle(m); a.append(m[:len(m) // 2]); b.append(m[len(m) // 2:])
            for app, lire in ((a, b), (b, a)):
                p = max(fam, key=lambda q: gain(q, app)[0]); choix[p] += 1; lus.append(gain(p, lire))
        v = sorted(x[0] for x in lus); m8 = sum(x[1][0] for x in lus) / len(lus); m3 = sum(x[1][1] for x in lus) / len(lus)
        print(f"hors échantillon, {nom} : {sum(v) / len(v):+.3f} doublement ({v[len(v) // 40]:+.3f} à {v[-1 - len(v) // 40]:+.3f}), points {m8:+.2f} ; {m3:+.2f} ; choisies {choix.most_common(3)}")
    print(f"{time.time() - t0:.0f} s")
