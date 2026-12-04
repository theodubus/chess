<!-- socle: couche=backlog zone=publique -->
# T-0036 — Chaque adversaire que classes.yml construit vise le jeu d'instructions de la machine de la CCRL, jamais au-delà

> statut : fait · origine : ADR-0044 · après : T-0035 · besoin : B-0095 · lu : backlog@50cdef73 · ref : J-2026-12-04-C

Un commit de `.github/workflows/classes.yml` : les recettes qui visent
`native` (Demolito, Simbelmyne, Willow ; Cadie et akimbo s'ils restent
construits) visent `haswell`, le reste de la recette de l'auteur
inchangé (ADR-0044) ; puis un run `vitesse` de chacun.

## Fait quand

- [x] aucune recette de `classes.yml` ne vise `native` : chacune vise `haswell` ou reste bornée sous Haswell, et le relevé le dit
- [x] chaque adversaire reconstruit a son run `vitesse`, relevé au journal et dans `tools/README.md`
