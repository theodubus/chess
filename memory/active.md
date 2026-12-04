<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**L-0025** (J-2026-12-04-P) : T-0040, le sondage Syzygy dans la
recherche, la racine et UCI. Code, tests et documentation faits
(J-2026-12-04-Q) ; restent le balayage de mutation des lignes neuves, la
revue, la pull request et sa CI (l'empreinte des quatre systèmes,
`pages.yml`). Le commit fusionné se révoque aussitôt (T-0043).

**À l'embarquement de `KING_BUCKETS_16`** (B-0020),
`engine/tests/candidat_reseau.rs` tombera : sa correction demande la
validation de Théo (J-2026-12-04-F).

**Le balayage d'après le `θ`** (J-2026-12-03-L) : plafonds 45
(`search.rs`) et 70 (`eval.rs`) à retrouver ; il ferme l'issue #353.

## Prochaines étapes

1. L-0025 livré, fusionné à CI verte, révoqué aussitôt.
2. T-0041 (`match.yml` donne les tables), puis T-0042 et T-0043.
3. JA-0004 (D-0059) : B-0020 à B-0024 et B-0096 à découper.
4. À chaque clôture de lot, ne pas commiter le rangement de
   C-0008@f5cf7dd7 (J-2026-11-30-W).
