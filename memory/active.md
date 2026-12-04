<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**L-0026 clos** (J-2026-12-04-X) : T-0041, pull request #361,
`match.yml` donne les tables au seul candidat (`tables_candidat`), la
chaîne dans `tools/tables-syzygy.sh` ; à fusionner à CI verte.
**T-0042**, prête : le mécanisme du sondage en vraies parties, sur
`18d13ba` (révoqué par `303a5d3`, atteignable depuis `main`).

**À l'embarquement de `KING_BUCKETS_16`** (B-0020),
`engine/tests/candidat_reseau.rs` tombera : sa correction demande la
validation de Théo (J-2026-12-04-F).

**Le balayage d'après le `θ`** (J-2026-12-03-L) : plafonds 45
(`search.rs`) et 70 (`eval.rs`) à retrouver ; il ferme l'issue #353.

## Prochaines étapes

1. La fusion de #361, puis T-0042 (skill `passer-a-l-ecran`), dans la
   session programmée.
2. Puis T-0043, le match, sur `18d13ba`.
3. JA-0004 (D-0059) : B-0020 à B-0024 et B-0096 à découper.
4. À chaque clôture de lot, ne pas commiter le rangement de
   C-0008@f5cf7dd7 (J-2026-11-30-W).
