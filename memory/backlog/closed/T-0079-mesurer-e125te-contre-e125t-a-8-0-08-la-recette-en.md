<!-- socle: couche=backlog zone=publique -->
# T-0079 — Mesurer e125te contre e125t à 8+0,08 : la recette en étapes contre la décroissance en cosinus, à données égales

> statut : fait · origine : J-2026-12-17-O · besoin : B-0123 · lu : backlog@99ec4dde · ref : J-2026-12-18-C

La suite écrite le 15 déc. (J-2026-12-15-AD, point 2) : e125te, e125t
refait à la recette en étapes de l'exemple de bullet, ramenée à 400
superlots, contre e125t, aux mêmes données, à la même architecture et
au même code. Deux candidats recommités sur le code du jour, chacun
révoqué aussitôt (skill `embarquer-un-reseau`) ; `match.yml` à
`8+0,08`, quatre jobs de 2 800 parties, graine « auto », les deux au
facteur 2,85 (F-0008), sans sonde des marges, e125te n'étant pas
candidat à l'embarquement. **Critère** : la recette en étapes remplace
la décroissance en cosinus pour les réseaux suivants si la borne basse
commune est au-dessus de zéro ; sinon le cosinus reste. La vague 8 de
B-0024 tient les seize jobs du compte jusque vers 22 h 37 le 17 déc.
(D-0004) : le match part à sa fin, la vague 9 réduite à douze.

## Fait quand

- [x] les deux candidats commités et révoqués, `tools/verify.sh` vert sur chacun avant sa révocation (E1.25t `b523d8b` révoqué par `629d5b2`, E1.25te `70a5cfa` révoqué par `b01b810`)
- [x] l'attendu, le critère et la puissance écrits au journal avant le premier job (J-2026-12-17-P)
- [x] le verdict rendu (skill `rendre-un-verdict`), et la recette des réseaux suivants dite au journal (J-2026-12-18-C)
