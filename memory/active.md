<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**L-0023 clos** (J-2026-12-04-J) : la spécification du sondage Syzygy,
ADR-0047 ; T-0039 à T-0043 ouvertes pour B-0058. **Théo a validé D-0060**
(J-2026-12-04-L) : T-0040 n'attend plus que T-0039, dont les tables
demandent l'hôte du miroir ouvert à la session, ou l'artefact d'un job ;
T-0041 est prête.

**À l'embarquement de `KING_BUCKETS_16`** (B-0020),
`engine/tests/candidat_reseau.rs` tombera : sa correction, refusée par
`tests.attendus`, demande la validation de Théo (J-2026-12-04-F).

**Le balayage d'après le `θ`** (J-2026-12-03-I, J-2026-12-03-L) :
plafonds 45 (`search.rs`) et 70 (`eval.rs`) à retrouver ; il ferme
l'issue #353.

## Prochaines étapes

1. La pull request de L-0023, fusionnée à CI verte par cette session.
2. Le prochain lot : T-0039 puis T-0041, hors des jalons ; T-0040
   ensuite, D-0060 validée.
3. JA-0004 (D-0059) : B-0020 à B-0024 et B-0096 se découpent en
   tâches, les réseaux par une séance sur la carte de Théo.
4. Le prochain balayage de mutation contre J-2026-12-03-L.
5. À chaque clôture de lot, ne pas commiter le rangement de
   C-0008@f5cf7dd7 (J-2026-11-30-W).
