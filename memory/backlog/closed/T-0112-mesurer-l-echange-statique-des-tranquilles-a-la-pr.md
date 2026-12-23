<!-- socle: couche=backlog zone=publique -->
# T-0112 — Mesurer l'échange statique des tranquilles à la profondeur que la LMR leur laisse

> statut : fait · origine : J-2026-12-22-AS · besoin : B-0069 · lu : backlog@8fbd3ad9 · ref : J-2026-12-23-D

`seet:12` : un tranquille qui perd plus de 12·p² à l'échange statique se
saute, p étant la profondeur que la LMR lui laissera, la forme de
Stockfish ; C40, à la profondeur pleine, avait perdu −4,26 ± 3,49. À l'écran,
× 0,882 de l'arbre pour 0,69 % des montées d'`alpha` détruites, 17 points par
point (J-2026-12-22-AS) ; avec les formes d'ordre, × 0,684 contre × 0,803 :
il ne s'y absorbe pas.

**L'attendu** : −2 à +6 Elo à 80 %, confiance faible : l'arbre vaut au plus
+19 (F-0015), et le terme de décision, qui a tué C40, en reprend une part
inconnue. **Le critère**, celui d'une technique ajoutée, borne basse « A
LIRE » au-dessus de zéro, aucun job ne le contredisant. Une marge en unités de l'échange, que le réseau ne change pas.
Il se code sur le `main` qui suit le verdict de T-0110, qui déplace la note
dont la LMR se sert.

## Fait quand

- [x] le candidat commité et révoqué, ses tests, son arbre celui de sa variante au rejeu : `0175a83` (J-2026-12-22-BO, J-2026-12-22-BQ)
- [x] son verdict à `8+0,08`, l'attendu et le critère écrits avant : +1,03 ± 2,61 Elo, non démontré, il n'entre pas (J-2026-12-23-D) ; aucun réglage gagnant pour F-0010
