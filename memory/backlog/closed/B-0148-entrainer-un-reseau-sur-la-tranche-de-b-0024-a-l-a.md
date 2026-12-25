<!-- socle: couche=backlog zone=publique -->
# B-0148 — Entraîner un réseau sur la tranche de B-0024, à l'architecture et à la recette du réseau qui joue

> statut : fait · origine : J-2026-12-22-U · lu : backlog@3a54c19c · ref : ce commit

Première suggestion de la deuxième revue de cap, retenue par Théo
(D-0100). La tranche de B-0024, close le 19 déc. (J-2026-12-19-A) :
192 jobs, 16,82 G positions apprises, 11,02 G gardées, étiquetées à
1 250 nœuds par N10r16h512 au second `θ`. Aucun réseau n'en a appris :
elle allait à B-0117, en réserve depuis D-0099. n10r16h512e, le réseau
qui joue, a appris sur les 16,81 G des n° 21 et 22 (F-0007),
étiquetées par N8tw50s800 et N9w50s800, plus faibles.

**Le réseau** : l'architecture et la recette de n10r16h512e, les données
pour seul levier. La tranche seule, au même volume, ou avec les 7,18 G
de B-0023 à 1 250 nœuds aussi : J-2026-12-15-S laisse ce choix à la
séance, qui le tranche et l'écrit avant.

**Attendu**, une inférence de confiance faible : +4 à +14 Elo contre
n10r16h512e — un étiqueteur meilleur de ~+64 par la chaîne des verdicts,
aux pentes relevées de 0,12 et 0,25 Elo de réseau par Elo d'étiqueteur
(J-2026-11-18-DD), un peu retiré pour l'étiquette à 1 250 nœuds.
**Coût** : la carte de Théo ~17 h 30, ~62 Go à télécharger, un match. Les
artefacts expirent du 15 au 18 mars 2027 (F-0005).

Les déclencheurs de B-0053 (les données de Leela mêlées), B-0066
(d'autres seaux de sortie) et B-0071 (la perte tenue à l'écart)
attendent cette séance.

**Le premier, n10r16h512f, ne s'embarque pas** : +1,36 ± 2,81 sur 16 800 parties
(J-2026-12-23-AK), sous son attendu. Reste n10r16h512g, son attendu récrit à la même
entrée : entraîné le 24 déc. (T-0114), son match est T-0141.

## Satisfait quand

- [x] la séance est jouée sur la carte de Théo et relevée dans ses attendus (J-2026-12-23-R)
- [x] le réseau a son verdict à `8+0,08` contre le réseau qui joue, embarqué ou non, et F-0009 dit ce que l'étiqueteur a rendu (J-2026-12-23-AK)
- [x] le second réseau, `n10r16h512g`, la tranche et B-0023 à 1 250 nœuds, entraîné (T-0114) et jugé à `8+0,08` (T-0141) : +3,10 ± 2,75, il joue (J-2026-12-24-AX)
- [x] son contrôle à `60+0,6` est relevé (T-0151, J-2026-12-25-N)
