<!-- socle: couche=backlog zone=publique -->
# T-0131 — Mesurer l'extension négative à trois plis, aux nœuds de coupure aussi

> statut : fait · origine : J-2026-12-23-AG · besoin : B-0115 · lu : backlog@3ef58755 · ref : J-2026-12-24-R

L'extension négative (C47) retire un pli au coup de la table quand il n'est pas
singulier et que la table promet la coupure ; à l'écran, trois plis, et aux nœuds de
coupure aussi, rendent l'arbre à × 0,896 (0,868 à 0,924), la plus grosse économie de
l'écran. Chez Stockfish, les étapes qui y ont mené : +1,81 puis +1,67 (`919da65d`),
+1,14 puis +1,66 (`a48573e1`), à leurs deux cadences ; la forme à trois plis partout est
une simplification, sans gain (`b0ac8a4e`).

## Fait quand

- [x] le candidat, à l'arbre de sa variante au nœud près, commité puis révoqué, sa rustine à l'attic (J-2026-12-23-AP)
- [x] son verdict à `8+0,08`, l'attendu et le critère écrits avant, au journal : +4,82 ± 2,60, adoptée (J-2026-12-24-R)
