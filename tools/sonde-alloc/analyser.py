#!/usr/bin/env python3
"""Lecteur de la sonde de l'allocation (`alloc-probe`, T-0122), la pendule du jour.

Chaque ligne JSON est un coup d'une vraie partie : la trace de la recherche
PROLONGÉE (jusqu'à `mult` budgets, depuis une copie de la table et des
historiques) et celle de la recherche NORMALE qui a joué. Une itération est
`[profondeur, instant_ms, coup, cp, nœuds, effort_pour_mille, changements]`.

1. la cohérence : la règle du jour, simulée sur la trace prolongée, rend-elle
   le coup que la recherche normale a joué ?
2. la comptabilité du temps : les arrêts, et le temps JETÉ dans les itérations
   interrompues ;
3. P(l'itération suivante change le coup), par classe de stabilité, avec
   l'intervalle à 95 % d'un rééchantillonnage des PARTIES ;
4. les douces proportionnelles à ces probabilités, calibrées au temps moyen de
   la règle du jour ; ce qu'elles ajoutent en plis d'accord avec l'oracle — la
   décision au bout de la trace —, apprises sur une moitié des parties,
   évaluées sur l'autre ;
5. les mêmes probabilités, à classe tenue, selon la stabilité du score et les
   changements de meilleur coup de l'itération (T-0125).

Usage : analyser.py fichier.jsonl [...]
"""
import json
import math
import random
import sys
from collections import defaultdict

PLIS_PAR_DOUBLEMENT = 1.38  # F-0015
MATE = 20_000
CLASSES = ["vient de changer", "2-3", "4-6", "7+"]
DU_JOUR = dict(zip(CLASSES, (1.825, 0.885, 0.513, 0.257)))
SEPTEMBRE = dict(zip(CLASSES, (26.1, 12.7, 7.3, 3.7)))
DURE = 3.0


def charger(chemins):
    coups = []
    for chemin in chemins:
        for ligne in open(chemin, encoding="utf-8"):
            try:
                coups.append(json.loads(ligne))
            except json.JSONDecodeError:
                pass  # ligne tronquée par un arrêt en cours de partie
    return [c for c in coups if c["ext"]]


def classe(ext, i):
    k = 1
    while i - k >= 0 and ext[i - k][2] == ext[i][2]:
        k += 1
    return CLASSES[0 if k == 1 else 1 if k <= 3 else 2 if k <= 6 else 3]


def simuler(c, douces, dure_f=DURE, m=1.0):
    """La règle du jour : pas d'itération après la douce de la classe, abandon
    à la dure. Rend (indice achevé, temps, cause, temps jeté)."""
    ext, b = c["ext"], c["budget"] * m
    dure = max(1, min(dure_f * b, c["remaining"] - 50))
    dernier, t = None, 0
    for i, it in enumerate(ext):
        if dernier is not None and t >= min(dure, b * douces[classe(ext, dernier)]):
            return dernier, t, "douce", 0
        if it[1] > dure:
            return dernier, dure, "dure", dure - t
        dernier, t = i, it[1]
    if abs(ext[-1][3]) > MATE:
        return dernier, t, "fin", 0
    if t >= min(dure, b * douces[classe(ext, dernier)]):
        return dernier, t, "douce", 0
    return dernier, dure, "dure", dure - t


def evaluer(coups, douces, dure_f=DURE, m=1.0):
    accord = temps = 0
    for c in coups:
        i, t, _, _ = simuler(c, douces, dure_f, m)
        accord += i is not None and c["ext"][i][2] == c["ext"][-1][2]
        temps += t
    return accord / len(coups), temps / sum(c["budget"] for c in coups)


def probabilites(coups):
    n = defaultdict(lambda: [0, 0])
    for c in coups:
        ext = c["ext"]
        for i in range(len(ext) - 1):
            v = n[classe(ext, i)]
            v[0] += 1
            v[1] += ext[i + 1][2] != ext[i][2]
    return {k: (n[k][1] + 1) / (n[k][0] + 2) for k in CLASSES}, {k: n[k][0] for k in CLASSES}


def calibrer(coups, proba, cible):
    lo, hi = 0.01, 60.0
    for _ in range(40):
        k = (lo + hi) / 2
        if evaluer(coups, {c: k * proba[c] for c in CLASSES})[1] > cible:
            hi = k
        else:
            lo = k
    return {c: lo * proba[c] for c in CLASSES}


MULTS = [0.35, 0.5, 0.71, 1.0, 1.41, 2.0]


def supplement(coups, douces):
    """Plis d'accord de `douces` sur la règle du jour, à temps ramené égal par
    la courbe de la règle du jour, budget multiplié."""
    a, t = evaluer(coups, douces)
    a0, t0 = evaluer(coups, DU_JOUR)
    courbe = [evaluer(coups, DU_JOUR, m=m) for m in MULTS]

    def temps_de(accord):
        for (x0, y0), (x1, y1) in zip(courbe, courbe[1:]):
            if x0 <= accord <= x1 and x1 > x0:
                return y0 * (y1 / y0) ** ((accord - x0) / (x1 - x0))
        return None

    te, te0 = temps_de(a), temps_de(a0)
    return PLIS_PAR_DOUBLEMENT * math.log2((te / t) / (te0 / t0)) if te and te0 else None


def par_partie(coups):
    d = defaultdict(list)
    for c in coups:
        d[c["game"]].append(c)
    return d


def tirages(coups, f, n):
    d, rng = par_partie(coups), random.Random(7)
    ids = sorted(d)
    out = [f([c for g in (rng.choice(ids) for _ in ids) for c in d[g]]) for _ in range(n)]
    return [x for x in out if x is not None]


def ic(v):
    v = sorted(v)
    return v[int(0.025 * len(v))], v[min(len(v) - 1, int(0.975 * len(v)))]


def main():
    coups = charger(sys.argv[1:])
    print(f"{len(coups)} coups, {len(par_partie(coups))} parties, horizon jusqu'à "
          f"{max(c['ext'][-1][1] / c['budget'] for c in coups):.1f} budgets")
    sims = [simuler(c, DU_JOUR) for c in coups]
    ok = sum(i is not None and c["ext"][i][2] == c["played"] for c, (i, *_) in zip(coups, sims))
    print(f"1. la règle simulée rend le coup joué : {100 * ok / len(coups):.1f} %")
    depense = sum(s[1] for s in sims)
    b = sum(c["budget"] for c in coups)
    causes = defaultdict(int)
    for s in sims:
        causes[s[2]] += 1

    def part_jetee(ens):
        s = [simuler(c, DU_JOUR) for c in ens]
        return 100 * sum(x[3] for x in s) / sum(x[1] for x in s)

    bas, haut = ic(tirages(coups, part_jetee, 300))
    print(f"2. temps / budget {depense / b:.3f} simulé, {sum(c['used'] for c in coups) / b:.3f} réel ; arrêts : "
          + ", ".join(f"{k} {100 * v / len(coups):.1f} %" for k, v in sorted(causes.items()))
          + f" ; temps JETÉ {part_jetee(coups):.1f} % [{bas:.1f} ; {haut:.1f}]")
    proba, effectif = probabilites(coups)
    tirs = tirages(coups, lambda e: probabilites(e)[0], 300)
    print("3. P(l'itération suivante change le coup) :")
    for k in CLASSES:
        bas, haut = ic([100 * t[k] for t in tirs])
        print(f"   {k:18} {100 * proba[k]:5.1f} % [{bas:.1f} ; {haut:.1f}], {effectif[k]} itérations ; {SEPTEMBRE[k]} % en septembre")
    cible = evaluer(coups, DU_JOUR)[1]
    neuves = calibrer(coups, proba, cible)
    print("4. douces recalées, en pour mille : " + ", ".join(f"{round(1000 * neuves[k])}" for k in CLASSES)
          + " ; du jour : " + ", ".join(f"{round(1000 * DU_JOUR[k])}" for k in CLASSES)
          + f" ; dans l'échantillon {supplement(coups, neuves)}")
    ids = sorted(par_partie(coups))
    random.Random(20261223).shuffle(ids)
    moitie = set(ids[: len(ids) // 2])
    for nom, app, test in (("A → B", moitie, None), ("B → A", None, moitie)):
        a = [c for c in coups if (c["game"] in moitie) == (app is not None)]
        e = [c for c in coups if (c["game"] in moitie) == (test is not None)]
        d = calibrer(a, probabilites(a)[0], evaluer(a, DU_JOUR)[1])
        v = tirages(e, lambda x, d=d: supplement(x, d), 100)
        s = supplement(e, d)
        print(f"   {nom} : {'hors de la courbe' if s is None else f'{s:+.2f} pli d’accord'}, IC 95 % "
              + (f"[{ic(v)[0]:+.2f} ; {ic(v)[1]:+.2f}]" if v else "—"))
    n = defaultdict(lambda: [0, 0])
    for c in coups:
        ext = c["ext"]
        for i in range(2, len(ext) - 1):
            k, change = classe(ext, i), ext[i + 1][2] != ext[i][2]
            ecart = abs(ext[i][3] - ext[i - 1][3])
            for cle in ((k, "score à moins de 12" if ecart < 12 else "score à 12 et plus"),
                        (k, f"{min(ext[i][6], 3)} changement(s)")):
                n[cle][0] += 1
                n[cle][1] += change
    print("5. la même, à classe tenue, selon le score et les changements de l'itération :")
    for k in CLASSES:
        print(f"   {k:18} " + " ; ".join(f"{q} {100 * g / t:.1f} % ({t})" for (kk, q), (t, g) in sorted(n.items()) if kk == k))


if __name__ == "__main__":
    main()
