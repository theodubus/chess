<!-- socle: couche=backlog zone=publique -->
# T-0132 — Mesurer la profondeur ajustée à la réduction du parent

> statut : fait · origine : J-2026-12-23-AG · besoin : B-0115 · lu : backlog@3ef58755 · ref : J-2026-12-24-AP

Un pli de plus quand le parent a réduit d'au moins trois plis et que la position ne
s'est pas dégradée pour l'adversaire, un de moins quand il a réduit d'au moins deux et
que les deux évaluations s'additionnent à plus de 166 ; à l'écran, × 0,952 (0,931 à
0,975), presque tout par le second sens : 6,4 millions de profondeurs abaissées contre
0,2 relevées. Chez Stockfish, le pli de plus a rendu +2,18 puis +1,17 (`a944f082`).

**Écrit le 23 déc.** (`tools/attic/t0132-reduction-du-parent.patch`), ses tests passent ;
il rend l'arbre de `recul` au nœud près, avec le réseau (J-2026-12-23-AO).

## Fait quand

- [x] le candidat, à l'arbre de sa variante au nœud près, commité puis révoqué, sa rustine à l'attic (J-2026-12-23-AP)
- [x] son verdict à `8+0,08`, l'attendu et le critère écrits avant, au journal (abandonnée, J-2026-12-24-AP)
