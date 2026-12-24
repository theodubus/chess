<!-- socle: couche=backlog zone=publique -->
# B-0125 — Mesurer les élagages des tranquilles notés par l'historique : le compte de coups et la futilité de Reckless, Berserk et Obsidian

> statut : fait · origine : J-2026-12-14-P · lu : backlog@56847829 · ref : J-2026-12-24-D

Relevé de T-0064 (J-2026-12-14-P), rang 2 du complément. Notre élagage
par compte de coups s'arrête à la profondeur 3 (`LMP_MAX_DEPTH`), au seuil
`LMP_BASE + d²` et sans épargner un coup qui donne échec ; notre
futilité des tranquilles (C39) s'arrête à 6 (`FP_MAX_DEPTH`), à marge
fixe `137 + 19·d`, lue à profondeur pleine.

1. **Le compte de coups de Reckless** (`8d7d1dd`, `src/search.rs`) :
   l'échec épargné, le seuil `(2818 + 78·impr/16 + 1351·d² +
   74·hist/1024)/1024`, sans plafond de profondeur ; « 2.84 +- 2.04 » à
   `8.0+0.08s` (`5e5443d`), « 9.46 +- 4.06 » à `40.0+0.40s`, et
   l'historique « 3.23 +- 2.16 » (`0941ecc`).
2. **La futilité notée par l'historique et la correction** (Reckless
   `00915e4`, « 3.63 +- 2.41 » à `8.0+0.08s`) **et lue à la profondeur
   réduite prévue** (Berserk `f594ab8`, « 3.94 +- 2.79 » à 10+0,1 et
   « 3.37 +- 2.48 » à 60+0,6 ; Obsidian `ed817fa`, « 5.07 +- 4.22 » à
   8+0,08), ce qui rejoint la forme par l'échange statique de B-0069.

**Attendu**, inférence de confiance faible : +1 à +5 chacun. **Coût** :
~15 lignes chacun ; les marges de la futilité, en unités d'évaluation,
passent par la sonde (F-0008).

**Le second écran** (J-2026-12-23-AG) : le compte jusqu'à 8 (T-0128) et la futilité à la
profondeur réduite (T-0133) partent en match ; `lmpech`, × 1,091, passe en queue.

## Satisfait quand

- [x] le compte de coups et la futilité de Reckless, Berserk et Obsidian : passés à l'écran, avec B-0069, l'attendu écrit avant (J-2026-12-23-AG, J-2026-12-23-J)
- [x] ce que l'écran désigne parmi ces élagages des tranquilles : son verdict à `8+0,08`, au journal : −1,47 ± 2,61 (J-2026-12-23-BH) et +0,52 ± 2,60 (J-2026-12-24-D), aucun n'entre
