#!/usr/bin/env python3
"""T-0190 : les treize grandeurs de la campagne SPSA de la pendule, sur la pendule ENCHAÎNÉE du jour.

    pendule_spsa.py <trace 8+0,08> <trace 3+2> [tirages]

Ce que vaut chaque camp de DÉPART (θ ± c₀) seul, puis des camps tirés au hasard : l'accord avec l'oracle, le temps
dépensé, la pendule la plus basse et le plus gros coup. Aucun choix n'en sort : on vérifie que ni une plage ni une
perturbation ne vide une pendule, et que chaque pas pèse à peu près autant. L'instrument est celui de
`facteurs_pendule.py`.
"""
import random, sys, time
from multiprocessing import Pool
import facteurs_pendule as f

N, GAMMA = 16_000, 0.101
# nom, départ, min, max, c_fin
P = [("INC_SOFT_CHANGED", 1825, 600, 4000, 200), ("INC_SOFT_RECENT", 885, 300, 2000, 100), ("INC_SOFT_SETTLED", 513, 150, 1200, 60),
     ("INC_SOFT_STABLE", 257, 80, 700, 30), ("INC_SOFT_LONG", 257, 80, 700, 25), ("INC_HORIZON_SIXTEENTHS", 0, -112, 240, 16),
     ("INC_HARD_PERCENT", 400, 150, 900, 45), ("INC_CLOCK_PERCENT", 50, 20, 75, 6), ("INC_INCREMENT_PERCENT", 100, 30, 150, 10),
     ("INC_BEHIND_PERCENT", 0, -100, 200, 20), ("INC_SCORE_SLOPE", 0, -400, 1200, 80), ("INC_EFFORT_SLOPE", 0, -100, 400, 25),
     ("INC_DROP_SLOPE", 0, -150, 400, 30)]
JOUR = tuple(p[1] for p in P)


def borne(x, a, b): return max(a, min(b, x))


def jouer(coups, inc, v, autre=None):
    a, b2, c3, d4, long, hor, dur, cap, part, ret, sc, ef, ch = v
    douces = (a, b2, c3, d4)
    r, acc, bas, dep, gros, apres = coups[0]["remaining"], 0, 1e9, 0, 0, {}
    for c in coups:
        ext = c["ext"]; k = 0; fac = []
        eux = (autre or {}).get(c["ply"] - 1, r)
        retard = max(0.25, 1 + ret / 100 * min((r - eux) / (1 + r + eux), 0))
        for i, it in enumerate(ext):
            k = k + 1 if i and ext[i - 1][2] == it[2] else 1
            cl, s, e, drop = c["etat"][i]
            g = (long if k >= 12 else douces[cl]) / 1000
            m = (1 + sc / 1e4 * (5 - min(s, 10))) * (1 + ef / 100 * (0.8 - e)) * (1 + ch / 1e4 * borne(drop, -20, 20))
            fac.append(g * retard * borne(m, 0.25, 4))
        b = max(1, min(16 * r / (240 + hor) + part / 100 * inc, max(1, r - 50)))
        dure = max(1, min(dur / 100 * b, cap / 100 * r, r - 50)); last, t = None, 0
        for i, it in enumerate(ext):
            if last is not None and t >= min(dure, b * fac[last]): break
            if it[1] > dure: t = dure; break
            last, t = i, it[1]
        else:
            if not (abs(ext[-1][3]) > f.MATE or t >= min(dure, b * fac[last])): t = dure
        acc += last is not None and ext[last][2] == ext[-1][2]
        r -= t; dep += t; gros = max(gros, t / (r + t)); bas = min(bas, r / inc); r += inc; apres[c["ply"]] = r
    return acc, bas, dep, gros, apres


TRACES = []
def un(v):
    out = []
    for camps, inc, horloges in TRACES:
        x = [jouer(cs, inc, v, horloges.get((g, "b" if s == "w" else "w"))) for (g, s), cs in camps.items()]
        out.append((sum(y[0] for y in x), min(y[1] for y in x), sum(y[2] for y in x), max(y[3] for y in x)))
    return v, out


if __name__ == "__main__":
    t0 = time.time()
    for ch in sys.argv[1:3]:
        camps, inc = f.ouvrir(ch)
        TRACES.append((camps, inc, {q: jouer(cs, inc, JOUR)[4] for q, cs in camps.items()}))
    n = [sum(len(v) for v in camps.values()) for camps, _, _ in TRACES]
    cas = [("la pendule du jour", JOUR)]
    for i, (nom, x, lo, hi, c) in enumerate(P):
        for s in (-1, 1):
            y = borne(round(x + s * c * N ** GAMMA), lo, hi); v = list(JOUR); v[i] = y; cas.append((f"{nom} {y}", tuple(v)))
        for y in (lo, hi):
            v = list(JOUR); v[i] = y; cas.append((f"  borne {nom} {y}", tuple(v)))
    rng = random.Random(20261227); m = int(sys.argv[3]) if len(sys.argv) > 3 else 10
    for j in range(m):
        d = [rng.choice((-1, 1)) for _ in P]
        for s in (1, -1):
            cas.append((f"tirage {j} {'+' if s > 0 else '−'}", tuple(borne(round(x + s * z * c * N ** GAMMA), lo, hi) for z, (_, x, lo, hi, c) in zip(d, P))))
    with Pool(4) as pool: res = pool.map(un, [v for _, v in cas], chunksize=2)
    ref = res[0][1]
    print("cas | doublements | points 8+0,08 ; 3+2 | temps | pendule la plus basse, en incréments | plus gros coup, part de la pendule")
    for (nom, _), (_, r) in zip(cas, res):
        pts = [100 * (a[0] - b[0]) / k for a, b, k in zip(r, ref, n)]
        g = sum(p / u for p, u in zip(pts, f.PAR_DOUBLEMENT)) / 2
        print(f"{nom:34} | {g:+.3f} | {pts[0]:+.2f} ; {pts[1]:+.2f} | × {r[0][2] / ref[0][2]:.3f} ; {r[1][2] / ref[1][2]:.3f} | {r[0][1]:.1f} ; {r[1][1]:.1f} | {r[0][3]:.2f} ; {r[1][3]:.2f}")
    print(f"{time.time() - t0:.0f} s")
