<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**L-0026 en cours** (J-2026-12-04-V) : T-0041, `match.yml` donne les
tables au seul candidat (`tables_candidat`), la chaîne de `classes.yml`
passée dans `tools/tables-syzygy.sh`. Restent les trois essais sur les
runners (le refus sur `main`, un match court de `18d13ba` avec et sans
tables, un job de `classes.yml`), la revue adversariale, la pull request.
**#360 fusionnée** (`563e136`) : le candidat `18d13ba`, révoqué par
`303a5d3`, est atteignable depuis `main`.

**À l'embarquement de `KING_BUCKETS_16`** (B-0020),
`engine/tests/candidat_reseau.rs` tombera : sa correction demande la
validation de Théo (J-2026-12-04-F).

**Le balayage d'après le `θ`** (J-2026-12-03-L) : plafonds 45
(`search.rs`) et 70 (`eval.rs`) à retrouver ; il ferme l'issue #353.

## Prochaines étapes

1. L-0026 : les essais, la revue, la pull request et sa fusion.
2. Puis T-0042 (le mécanisme en vraies parties) et T-0043 (le match) sur
   `18d13ba`.
3. JA-0004 (D-0059) : B-0020 à B-0024 et B-0096 à découper.
4. À chaque clôture de lot, ne pas commiter le rangement de
   C-0008@f5cf7dd7 (J-2026-11-30-W).
