"""lire.py temoin.jsonl forme.jsonl [...] : arbre contre le témoin, IC 95 % par rééchantillonnage des parties, positions changées, réduction moyenne si le binaire la compte."""
import json, random, sys
lire = lambda c: [json.loads(l) for l in open(c)]
def pp(r):
    s = {}
    for x in r: s[x["partie"]] = s.get(x["partie"], 0) + x["noeuds"]
    return s
R = [(c, lire(c)) for c in sys.argv[1:]]
base = pp(R[0][1]); P = sorted(base); t = random.Random(20261226)
T = [[t.choice(P) for _ in P] for _ in range(2000)]; B = [sum(base[p] for p in x) for x in T]
r0 = None
for c, r in R:
    assert len(r) == len(R[0][1]), c
    n = pp(r); ic = sorted(sum(n[p] for p in x) / b for x, b in zip(T, B))
    ch = sum(a["noeuds"] != b["noeuds"] for a, b in zip(r, R[0][1])) / len(r)
    l = f"{c.rsplit('/',1)[-1][:-6]:10} × {sum(n.values())/sum(base.values()):.3f} ({ic[50]:.3f} à {ic[1949]:.3f}) ; {100*ch:.0f} % des positions changées"
    if r[0].get("sonde"):
        s = [sum(x["sonde"][i] for x in r) for i in range(6)]; red = s[3] / s[2]; r0 = red if r0 is None else r0
        l += f" ; réduction {red:.4f} ({red-r0:+.4f}) ; 1er coup {100*s[1]/s[0]:.2f} %"
    print(l)
