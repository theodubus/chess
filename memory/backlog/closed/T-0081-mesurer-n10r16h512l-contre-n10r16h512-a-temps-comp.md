<!-- socle: couche=backlog zone=publique -->
# T-0081 — Mesurer n10r16h512l contre N10r16h512 à temps compensé : son évaluation à nœud égal, en complément du match à temps égal

> statut : fait · origine : J-2026-12-17-AB · besoin : B-0021 · après : T-0071 · lu : backlog@3ab6edc4 · ref : J-2026-12-18-Y

Décidée par Théo en séance (D-0086). Le match de B-0021 contre le
réseau qui joue se joue à temps égal, et son critère arrête l'axe des
couches s'il perd. Mais n10r16h512l est environ deux fois plus lent par
nœud : de l'ordre de −110 à −145 Elo dus au seul temps, par une
estimation qui combine le rejeu de T-0071 (le produit creux à −18,2 %
du dense, J-2026-12-17-Y) et la sonde de J-2026-12-16-P (le dense à
+177 % du réseau qui joue), convertis par F-0015 — pas une mesure. Une
défaite à temps égal ne dirait donc pas si l'évaluation est meilleure ;
ce match le dit.

**Le handicap se mesure, il ne s'estime pas** : le rapport des nœuds
par seconde du candidat à couches, avec le code qui jouera, et de
N10r16h512, au rejeu (`tools/sonde-inference/rejeu.py --nps`, skill
`mesurer-l-inference`), sur le binaire AVX2. Le candidat reçoit ce
rapport de temps en plus (l'entrée `cadence_candidat` de
`.github/workflows/match.yml`, skill `lancer-un-match`), le même
facteur des marges que son match à temps égal.

**Ce qu'il décide, écrit avant de lancer** : gagnant à temps compensé
et perdant à temps égal, l'axe ne s'arrête pas — l'inférence est trop
lente, et l'accélérer (T-0077, le code machine du produit creux) vaut
d'être poursuivi, puis le match à temps égal se refait ; perdant aux
deux, l'axe s'arrête ; gagnant à temps égal, il s'embarque selon
B-0021, et ce match n'en est que le diagnostic.

## Fait quand

- [x] le rapport des nœuds par seconde du candidat et de N10r16h512 mesuré au rejeu, au journal (J-2026-12-18-S : × 0,484)
- [x] l'attendu, le critère et la puissance écrits avant ; le verdict à temps compensé rendu (skill `rendre-un-verdict`), et ce qu'il décide pour l'axe au journal (J-2026-12-18-T ; J-2026-12-18-Y : +18,68 ± 3,33 sur 10 800 parties, gagnant ; l'axe continue par B-0140)
