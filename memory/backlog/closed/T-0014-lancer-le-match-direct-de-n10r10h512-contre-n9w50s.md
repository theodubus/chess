<!-- socle: couche=backlog zone=publique -->
# T-0014 — Lancer le match direct de N10r10h512 contre N9w50s800, son attendu, son critère et sa puissance écrits avant

> statut : fait · origine : J-2026-11-29-D · besoin : B-0013 · après : T-0013 · lu : backlog@1a2398b5 · ref : J-2026-11-29-H

Le match direct que demande le critère de B-0013, écrit avant la séance
d'architecture : N10r10h512 contre N9w50s800, le réseau qui joue, quatre
jobs de 2 800 parties à `8+0,08` par `match.yml`, binaire AVX2 des deux
côtés, graine `auto`, livre `tools/book.epd`, SHA entiers. L'attendu, le
critère (sa borne basse mise en commun au-dessus de zéro) et la
puissance s'écrivent au journal avant de lancer (skill
`lancer-un-match`), l'attendu tenant compte des nœuds par seconde
relevés par T-0013. Le match dure ~5 h : la séance passe la main à la
fin de l'attente.

## Fait quand

- [x] l'attendu, le critère et la puissance sont au journal avant le premier job (J-2026-11-29-H, `346ab96`)
- [x] les quatre jobs sont lancés, leurs runs au journal (J-2026-11-29-H)
