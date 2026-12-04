<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**L-0024 clos** (J-2026-12-04-O) : le pont vers `shakmaty-syzygy` et
les tables des tests (T-0039), sans la recherche ; pull request #359, à
fusionner à CI verte. **T-0040** (le sondage dans la recherche, la racine
et UCI ; D-0060 validée, J-2026-12-04-L) et **T-0041** (`match.yml`
donne les tables) sont prêtes, hors des jalons (B-0058). L'environnement
« chess » ouvre le miroir des tables à la session.

**À l'embarquement de `KING_BUCKETS_16`** (B-0020),
`engine/tests/candidat_reseau.rs` tombera : sa correction, refusée par
`tests.attendus`, demande la validation de Théo (J-2026-12-04-F).

**Le balayage d'après le `θ`** (J-2026-12-03-I, J-2026-12-03-L) :
plafonds 45 (`search.rs`) et 70 (`eval.rs`) à retrouver ; il ferme
l'issue #353.

## Prochaines étapes

1. La pull request de L-0024 (#359), fusionnée à CI verte par la
   session qui passe la main.
2. Le prochain lot : T-0040, puis T-0041 ; T-0042 et T-0043 ensuite.
3. JA-0004 (D-0059) : B-0020 à B-0024 et B-0096 se découpent en
   tâches, les réseaux par une séance sur la carte de Théo.
4. Le prochain balayage de mutation contre J-2026-12-03-L.
5. À chaque clôture de lot, ne pas commiter le rangement de
   C-0008@f5cf7dd7 (J-2026-11-30-W).
