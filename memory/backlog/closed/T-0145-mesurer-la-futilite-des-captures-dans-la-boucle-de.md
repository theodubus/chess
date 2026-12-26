<!-- socle: couche=backlog zone=publique -->
# T-0145 — Mesurer la futilité des captures dans la boucle des coups

> statut : fait · origine : J-2026-12-24-M · besoin : B-0115 · lu : backlog@83f7384d · ref : J-2026-12-26-B

Forme `fpc` du quatrième écran, × 0,948, 0,03 % des montées d'`alpha` détruites (J-2026-12-24-E) :
jusqu'à la profondeur 8, une capture qui ne donne pas échec et ne promeut pas se saute quand
l'évaluation, une marge et la valeur de la prise restent sous `alpha`. Tests lus : J-2026-12-24-M,
rang 4. Ses marges sont celles de Stockfish 19, à l'échelle du réseau : elles passent par
`network_margin`.

## Fait quand

- [x] le candidat, à l'arbre de sa variante au nœud près, avec son test, commité puis révoqué, sa rustine à l'attic
- [x] son verdict à `8+0,08`, l'attendu et le critère écrits avant, au journal (J-2026-12-26-B, abandonnée)
