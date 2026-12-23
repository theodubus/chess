#!/usr/bin/env python3
"""Sonde de T-0127 : la pendule restante, le temps dépensé et la profondeur atteinte, par numéro de coup.

Lit le journal cutechess `-debug all` que `match.yml` écrit quand `sonde : oui` ; les deux
camps sont le même moteur, donc confondus. Usage : sonde-candidat.py <journal> [binaire] [tables].
"""
import re
import statistics as st
import sys
from collections import defaultdict

LIGNE = re.compile(r"^(\d+) ([<>])(\S+?)\((\d+)\): (.*)$")
encours, numero, profondeur, partie = {}, defaultdict(int), {}, defaultdict(int)
coups = defaultdict(list)  # numéro du coup dans la partie -> (pendule, dépensé, profondeur)
base = inc = None
fins = []

for brut in open(sys.argv[1], errors="replace"):
    m = LIGNE.match(brut.rstrip("\n"))
    if not m:
        continue
    t, sens, cle, msg = int(m[1]), m[2], (m[3], m[4]), m[5]
    if sens == ">":
        if msg == "ucinewgame":
            if numero[cle]:
                fins.append(numero[cle])
            numero[cle] = 0
            partie[cle] += 1
        elif msg.startswith("position"):
            coups_joues = msg.split(" moves ")[1].split() if " moves " in msg else []
            blanc = " w " in msg.split(" moves ")[0] or "startpos" in msg
            encours[cle] = "w" if blanc == (len(coups_joues) % 2 == 0) else "b"
        elif msg.startswith("go ") and "wtime" in msg:
            champs = dict(re.findall(r"(\w+) (\d+)", msg))
            camp = encours.get(cle)
            if camp not in ("w", "b"):
                continue
            pendule = int(champs[camp + "time"])
            inc = int(champs.get(camp + "inc", 0))
            base = max(base or 0, pendule)
            numero[cle] += 1
            profondeur[cle] = 0
            encours[cle] = (t, pendule)
    elif msg.startswith("info ") and (d := re.search(r"\bdepth (\d+)", msg)):
        profondeur[cle] = int(d[1])
    elif msg.startswith("bestmove") and isinstance(encours.get(cle), tuple):
        t0, pendule = encours.pop(cle)
        coups[numero[cle]].append((pendule, t - t0, profondeur.get(cle, 0)))

fins += [n for n in numero.values() if n]
total = sum(len(v) for v in coups.values())
print(f"{total} coups lus, {sum(partie.values()) // 2} parties, pendule la plus haute {base} ms, incrément {inc} ms")
if not total:
    sys.exit("aucun coup lu : le journal n'est pas celui d'une sonde")
print(f"coups par camp et par partie : médiane {st.median(fins)}, max {max(fins)}")
print("coup    n  pendule médiane (10e ; 90e centile), s   dépensé médian / moyen, s   part de la pendule   profondeur médiane")
for n in [1, *range(5, max(coups) + 1, 5), 33]:
    v = coups.get(n)
    if not v or len(v) < 5:
        continue
    p = sorted(x[0] / 1000 for x in v)
    d = [x[1] / 1000 for x in v]
    print(f"{n:4d} {len(v):4d}  {st.median(p):8.2f} ({p[len(p) // 10]:.2f} ; {p[9 * len(p) // 10]:.2f})"
          f"   {st.median(d):7.2f} / {st.mean(d):.2f}   {st.mean(x[1] / x[0] for x in v):.3f}   {st.median(x[2] for x in v)}")
bas = min(x[0] - x[1] for v in coups.values() for x in v)
print(f"pendule la plus basse après un coup : {bas} ms ; budgets de six incréments : {6 * (inc or 0)} ms")
