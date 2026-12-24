<!-- socle: couche=backlog zone=publique -->
# T-0128 — Mesurer l'élagage par compte de coups jusqu'à la profondeur 8

> statut : fait · origine : J-2026-12-23-AG · besoin : B-0125 · lu : backlog@3ef58755 · ref : J-2026-12-24-D

L'élagage par compte de coups s'arrête à la profondeur 3 (`LMP_MAX_DEPTH`) ; à
l'écran, l'étendre à 8, au même seuil `5 + d²`, moitié moins sans amélioration, rend
l'arbre à × 0,957 (0,938 à 0,980) en détruisant 0,21 % des montées d'`alpha` d'un
tranquille : vingt points d'arbre par point, le double de ce que la règle demande.
6 rend × 0,962, 12 × 0,970. Reckless n'a pas de plafond (« 2.84 +- 2.04 » à
`8.0+0.08s`, « 9.46 +- 4.06 » à `40.0+0.40s`).

## Fait quand

- [x] le candidat, à l'arbre de sa variante au nœud près, commité puis révoqué, sa rustine à l'attic (J-2026-12-23-AN)
- [x] son verdict à `8+0,08`, l'attendu et le critère écrits avant, au journal : +0,52 ± 2,60, il n'entre pas (J-2026-12-24-D)
