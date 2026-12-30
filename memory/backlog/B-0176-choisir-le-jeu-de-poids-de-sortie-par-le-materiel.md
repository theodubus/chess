<!-- socle: couche=backlog zone=publique -->
# B-0176 — Choisir le jeu de poids de sortie par le matériel et la présence des dames, comme Caissa et Stockfish

> statut : ouvert · origine : J-2026-12-30-Q · lu : backlog@c7c9ea1e

Notre réseau a huit jeux de poids de sortie, choisis par le nombre de pièces. En faire seize, plus fins sur ce même nombre, a perdu 9,68 ± 2,70 Elo, un des seize n'ayant rien appris (J-2026-12-28-B@a36334e9, B-0171@23a024fc).

**Ce que font les autres**, lu le 30 déc. dans onze moteurs (J-2026-12-30-Q) : neuf en ont huit, par le nombre de pièces. Les deux qui en ont plus gardent huit tranches de matériel et y croisent les dames : Caissa, seize, « une dame est-elle sur l'échiquier », +1,40 ± 1,08 à `10+0,1` et +1,35 ± 1,28 à `60+0,6` ; Stockfish, trente-deux en octobre, 192 en novembre, mêlés à d'autres changements.

**L'attendu**, *confiance faible* : +1 à +4 Elo, et aucun temps de plus par position, le moteur lisant seulement un autre jeu de poids. **À se décider avant l'entraînement long** (B-0028).

## Satisfait quand

- [ ] des seaux de sortie croisés avec les dames, mesurés contre le même réseau à huit seaux, leur verdict au journal
- [ ] la forme de l'entraînement long le dit
