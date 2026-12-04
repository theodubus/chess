<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**L-0025 clos** (J-2026-12-04-S) : le sondage Syzygy (T-0040), pull
request #360, candidat `18d13ba`. **Sa révocation attend D-0061** (les
21 tests qu'elle retire) : à la réponse, la rustine de l'attic à
l'envers, le registre à « oui », la CI, puis la fusion en `merge`.
**T-0041** (`match.yml` donne les tables) est prête, hors des jalons.

**À l'embarquement de `KING_BUCKETS_16`** (B-0020),
`engine/tests/candidat_reseau.rs` tombera : sa correction demande la
validation de Théo (J-2026-12-04-F).

**Le balayage d'après le `θ`** (J-2026-12-03-L) : plafonds 45
(`search.rs`) et 70 (`eval.rs`) à retrouver ; il ferme l'issue #353.

## Prochaines étapes

1. À la réponse de D-0061 : révoquer, puis fusionner #360 en `merge`.
2. Le prochain lot : T-0041, puis T-0042 et T-0043 sur `18d13ba`.
3. JA-0004 (D-0059) : B-0020 à B-0024 et B-0096 à découper.
4. À chaque clôture de lot, ne pas commiter le rangement de
   C-0008@f5cf7dd7 (J-2026-11-30-W).
