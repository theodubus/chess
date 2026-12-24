#!/usr/bin/env python3
"""formes.py : les facteurs de Reckless (8d7d1dd) posés sur la douce du jour, un par un, constantes telles
quelles, l'échelle seule recalée au temps moyen ; le gain en plis d'accord à temps égal, IC 95 % par les parties."""
import os, random, sys
from multiprocessing import Pool
sys.argv = sys.argv[:1]
import score as S, analyser as A

def etats(c):
    ext, moy, s, pv, out = c["ext"], None, 0, 0, []
    for i, it in enumerate(ext):
        cp = it[3]; moy = cp if moy is None else int((moy + cp) / 2)
        s = s + 1 if abs(cp - moy) < 12 else 0
        pv = pv + 1 if i and ext[i-1][2] == it[2] else 0
        out.append((A.CLASSES.index(A.classe(ext, i)), dict(s=s, pv=pv, effort=it[5] / 1000, chute=c["avant"] - cp, chg=it[6])))
    c["etat"] = out
import math
F = {
 "score stable":  lambda e: max(1.2664 - 0.0416 * e["s"], 0.8642),
 "effort":        lambda e: max(3.1838 - 2.6554 * e["effort"], 0.5460),
 "chute":         lambda e: min(max(0.7426 + 0.0480 * e["chute"], 0.7214), 1.4031),
 "changements":   lambda e: 1.15 + math.log1p(0.2526 * e["chg"]),
}
F["score+effort"] = lambda e: F["score stable"](e) * F["effort"](e)
F["score+effort+chute"] = lambda e: F["score+effort"](e) * F["chute"](e)
# Le score du coup précédent du même camp, tel que la recherche normale l'a laissé.
prec = {}
for c in S.COUPS:
    cle = (c["game"], c["side"]); fin = [x for x in c["norm"]][-1][3] if c.get("norm") else c["ext"][-1][3]
    c["avant"] = prec.get(cle, fin); prec[cle] = fin
for c in S.COUPS: etats(c)
fab = lambda nom: (lambda ech: (lambda k, e: ech * S.JOUR[k] * F[nom](e)))
S.jour = lambda k, e: S.JOUR[k]
def un(args):
    nom, graine = args; d = {}
    for c in S.COUPS: d.setdefault(c["game"], []).append(c)
    rng = random.Random(graine); ids = sorted(d)
    ens = S.COUPS if graine == 0 else [c for g in (rng.choice(ids) for _ in ids) for c in d[g]]
    ech = S.caler(ens, fab(nom)); return nom, graine, ech, S.gain(ens, fab(nom)(ech))
if __name__ == "__main__":
    n = int(os.environ.get("N", "40"))
    with Pool(int(os.environ.get("P", "2"))) as p: r = p.map(un, [(k, g) for k in F for g in range(n + 1)], chunksize=2)
    for k in F:
        pt = [(e, g) for m, i, e, g in r if m == k and i == 0][0]; v = sorted(g for m, i, e, g in r if m == k and i and g is not None)
        print(f"{k:20} échelle {pt[0]:.3f}  gain {pt[1]:+.3f} pli  [{v[max(0,int(.025*len(v)))]:+.3f} ; {v[min(len(v)-1,int(.975*len(v)))]:+.3f}]")
