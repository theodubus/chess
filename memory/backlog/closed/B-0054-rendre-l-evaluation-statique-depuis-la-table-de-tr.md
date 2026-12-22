<!-- socle: couche=backlog zone=publique -->
# B-0054 — Rendre l'évaluation statique depuis la table de transposition

> statut : fait · origine : J-2026-11-17-AF · après : B-0108 · priorité : basse · lu : backlog@c40befb4 · ref : J-2026-12-21-AL, J-2026-12-22-AP

**Retenue au tri de B-0065** (T-0094, J-2026-12-21-AL), dans JA-0009 après B-0108 :
le mot de données d'une entrée garde quatorze bits libres (50 à 63,
`engine/src/tt.rs` à `ab3de2c`) ; une évaluation brute qui y tient
(± 8 191), relue seulement quand la clé concorde, est celle qu'on
recalculerait, et une autre ne s'y range pas : l'entrée garde sa taille,
l'arbre ne bouge pas, et le rejeu (skill `mesurer-l-inference`) mesure
le gain sans match. Stockfish range ainsi l'évaluation statique. Elle attend
B-0108, qui récrit la table et la quiescence.

Une entrée de la table de transposition trouvée rend aussi l'évaluation
statique de sa position, sans la recalculer (file, phase 2). Pur seulement
si l'entrée garde sa taille : sinon la capacité change, et l'arbre avec,
et c'est un match plutôt que `tools/timing.sh`. Sa vitesse se mesure sur
l'évaluation qui joue, le réseau, que le banc ne mesure pas encore
(B-0055).

T-0099 porte les deux ensemble depuis J-2026-12-22-I : la table dans la
quiescence n'est pas entrée seule, et ce mécanisme-ci est ce qui lui rend
une part de son temps.

## Satisfait quand

- [x] l'agent a décidé de la tester ou de l'abandonner, marge contre coût (D-0021) : testée (J-2026-12-21-AL)
- [x] si testée : le gain mesuré au réseau, à arbre identique, ou un match si l'entrée change de taille : × 0,967 du temps (J-2026-12-22-K), entré avec B-0108 (J-2026-12-22-AP)
