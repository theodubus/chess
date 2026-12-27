<!-- socle: couche=backlog zone=publique -->
# B-0165 — Reprendre le réseau à couches avec l'inférence de Reckless : huit bits, quatre produits à la fois, les neurones rangés pour grouper les zéros

> statut : fait · origine : J-2026-12-26-AG · lu : backlog@069df116 · ref : J-2026-12-27-AF

B-0021 est abandonné sur une condition : un levier qui porte un réseau à couches au-dessus de ~0,8 fois la vitesse de celui qui joue. Reckless a fait le même passage avec un gain à temps égal,
+8,45 ± 4,00 en court et +13,52 ± 4,94 en long, sur une inférence que nous n'avons pas (J-2026-12-26-AG) : activations `u8`, poids `i8`, quatre produits à la fois, neurones permutés.

**Attendu**, confiance faible : le rapport de vitesse de 0,559 à 0,70 à 0,85 ; à l'équilibre vers 0,85, le gain à temps égal irait de −10 à +5 Elo, davantage à cadence longue.

## Satisfait quand

- [x] n10r16h512l à huit bits mesuré au rejeu contre le réseau qui joue, son rapport de vitesse et son écart à l'entraîneur au journal (J-2026-12-26-AK, J-2026-12-26-AL)
- [x] au-dessus de 0,8 : son match à temps égal, à `8+0,08` puis à `60+0,6`, et son verdict — × 0,88, +2,03 ± 2,70 puis +3,42 ± 5,34 (J-2026-12-27-T, J-2026-12-27-AF)
