#!/usr/bin/env python3
"""T-0140 : deux traces de `alloc-probe`, deux cadences, la même question.

    comparer.py <trace de référence> <trace de l'autre cadence> [tirages]

P(l'itération suivante change le coup) par classe de stabilité, puis leur rapport, IC 95 % par
rééchantillonnage des parties, chaque trace tirée à part. Deux lectures : `utile`, les seules itérations
finies entre 0,1 et 3 budgets, là où une échéance douce ou la dure peut couper ; `toutes`, celle de
`analyser.py`. Puis, par tranche de demi-coups, la part du budget dépensée, la pendule restante et la
part des coups arrêtés dans chaque classe.
"""
import json
import lzma
import random
import sys
from collections import defaultdict

CLASSES = ["vient de changer", "2-3", "4-6", "7+"]
TRANCHES = [(0, 19), (20, 39), (40, 59), (60, 79), (80, 400)]


def ouvrir(chemin):
    f = lzma.open(chemin, "rt") if chemin.endswith(".xz") else open(chemin, encoding="utf-8")
    for ligne in f:
        try:
            coup = json.loads(ligne)
        except json.JSONDecodeError:
            continue
        if coup["ext"]:
            yield coup


def classes(ext):
    """La classe de stabilité de chaque itération, en un passage."""
    suite, rendu = 0, []
    for i, it in enumerate(ext):
        suite = suite + 1 if i and ext[i - 1][2] == it[2] else 1
        rendu.append(0 if suite == 1 else 1 if suite <= 3 else 2 if suite <= 6 else 3)
    return rendu


def charger(chemin):
    """Par partie, les comptes (itérations, changements) par lecture et par classe ; et les coups."""
    parties, tranches = defaultdict(lambda: [[0] * 8, [0] * 8]), defaultdict(list)
    for c in ouvrir(chemin):
        ext, cl = c["ext"], classes(c["ext"])
        compte = parties[c["game"]]
        for i in range(len(ext) - 1):
            change = ext[i + 1][2] != ext[i][2]
            utile = 0.1 * c["budget"] <= ext[i][1] <= 3 * c["budget"]
            for lecture, garde in enumerate((utile, True)):
                if garde:
                    compte[lecture][2 * cl[i]] += 1
                    compte[lecture][2 * cl[i] + 1] += change
        fin = max((i for i, it in enumerate(ext) if it[1] <= c["used"]), default=0)
        tranche = next(k for k, (a, b) in enumerate(TRANCHES) if a <= c["ply"] <= b)
        tranches[tranche].append((c["used"] / c["budget"], c["remaining"], cl[fin], ext[fin][0]))
    return dict(parties), tranches


def probas(comptes, lecture):
    total = [sum(p[lecture][k] for p in comptes) for k in range(8)]
    return [(total[2 * k + 1] + 1) / (total[2 * k] + 2) for k in range(4)], total[::2]


def ic(v):
    v = sorted(v)
    return v[int(0.025 * len(v))], v[min(len(v) - 1, int(0.975 * len(v)))]


def mediane(v):
    v = sorted(v)
    return v[len(v) // 2]


def main():
    tirages = int(sys.argv[3]) if len(sys.argv) > 3 else 1000
    (a, ta), (b, tb) = charger(sys.argv[1]), charger(sys.argv[2])
    rng = random.Random(20261224)
    pa, pb = list(a.values()), list(b.values())
    print(f"référence {len(pa)} parties, {sum(map(len, ta.values()))} coups ; autre {len(pb)} parties, "
          f"{sum(map(len, tb.values()))} coups")
    for lecture, nom in enumerate(("utile, 0,1 à 3 budgets", "toutes les itérations")):
        ra, na = probas(pa, lecture)
        rb, nb = probas(pb, lecture)
        tires = [(probas(rng.choices(pa, k=len(pa)), lecture)[0], probas(rng.choices(pb, k=len(pb)), lecture)[0])
                 for _ in range(tirages)]
        print(f"— {nom}")
        for k, classe in enumerate(CLASSES):
            ia, ib = ic([100 * t[0][k] for t in tires]), ic([100 * t[1][k] for t in tires])
            ir = ic([t[1][k] / t[0][k] for t in tires])
            print(f"  {classe:17} {100 * ra[k]:5.1f} % [{ia[0]:.1f} ; {ia[1]:.1f}] ({na[k]})   "
                  f"{100 * rb[k]:5.1f} % [{ib[0]:.1f} ; {ib[1]:.1f}] ({nb[k]})   "
                  f"rapport {rb[k] / ra[k]:.2f} [{ir[0]:.2f} ; {ir[1]:.2f}]")
    for nom, t in (("référence", ta), ("autre", tb)):
        print(f"— {nom} : demi-coups | coups | dépensé / budget moyen | pendule médiane (ms) | classe à l'arrêt, % | prof.")
        for k, (x, y) in enumerate(TRANCHES):
            if t[k]:
                part = [100 * sum(c[2] == j for c in t[k]) / len(t[k]) for j in range(4)]
                print(f"  {x:3}-{y:3} | {len(t[k]):5} | {sum(c[0] for c in t[k]) / len(t[k]):.3f} | "
                      f"{mediane([c[1] for c in t[k]]):6} | {' '.join(f'{p:.0f}' for p in part)} | "
                      f"{mediane([c[3] for c in t[k]])}")


if __name__ == "__main__":
    main()
