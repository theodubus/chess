#!/usr/bin/env python3
"""T-0126 : ce que vaudrait au plus le coup d'une itération interrompue, sur la pendule du jour.

    interrompue.py <trace 8+0,08> <trace 3+2>

La règle en place, sur la pendule enchaînée de `facteurs_pendule.py`. Pour chaque coup où l'échéance dure tombe
dans l'itération i + 1 : le coup de cette itération, ACHEVÉE dans la trace, contre celui de l'itération i. C'est
un majorant : la trace ne dit pas si le changement était trouvé quand l'horloge a sonné. IC 95 % par
rééchantillonnage des parties.
"""
import random
import sys

import facteurs_pendule as fp


def lire(coups, inc):
    """Par coup : (interrompu, l'itération achevée change le coup, accord gagné, part de l'itération faite)."""
    r, lus = coups[0]["remaining"], []
    for c in coups:
        ext = c["ext"]
        f = fp.multiplicateurs(fp.JOUR, c["etat"])
        b = max(1, min(r / fp.D + fp.PART * inc, max(1, r - 50)))
        dure = max(1, min(fp.DUR * b, fp.PLAFOND * r, r - 50))
        last, t, suite = None, 0, None
        for i, it in enumerate(ext):
            if last is not None and t >= min(dure, b * f[last]):
                break
            if it[1] > dure:
                suite, faite = it, (dure - t) / max(it[1] - t, 1)
                t = dure
                break
            last, t = i, it[1]
        if suite is None or last is None:
            lus.append((0, 0, 0, 0.0))
        else:
            oracle, avant, apres = ext[-1][2], ext[last][2], suite[2]
            lus.append((1, int(avant != apres), (apres == oracle) - (avant == oracle), faite))
        r += inc - t
    return lus


def main():
    for chemin in sys.argv[1:3]:
        camps, inc = fp.ouvrir(chemin)
        parties = {}
        for (g, _), coups in camps.items():
            parties.setdefault(g, []).extend(lire(coups, inc))

        def bilan(lots):
            tous = [x for g in lots for x in parties[g]]
            n = len(tous)
            pris = [x for x in tous if x[0]]
            change = [x for x in pris if x[1]]
            return (100 * len(pris) / n, 100 * len(change) / max(len(pris), 1), 100 * sum(x[2] for x in tous) / n,
                    100 * sum(x[2] * x[3] for x in tous) / n)

        rng, noms = random.Random(20261226), sorted(parties)
        tirages = [bilan([rng.choice(noms) for _ in noms]) for _ in range(1000)]
        print(f"incrément {inc} ms, {sum(map(len, parties.values()))} coups, {len(noms)} parties")
        for k, (nom, v) in enumerate(zip(
                ("coups interrompus, %", "dont l'itération achevée change le coup, %", "accord gagné, points, majorant",
                 "le même, pondéré par la part faite de l'itération"), bilan(noms))):
            bornes = sorted(t[k] for t in tirages)
            print(f"  {nom} : {v:.2f} ({bornes[25]:.2f} à {bornes[974]:.2f})")


main()
