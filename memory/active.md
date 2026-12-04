<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**L-0022 clos** (J-2026-12-04-E et F), sur la branche
`ccr-42d8e1cd-lc6uo6` : `tools/candidat-reseau.py` part de
l'architecture en place et refuse avant d'écrire ce qu'il ne sait pas
faire (B-0072 clos) ; `engine/tests/candidat_reseau.rs` l'éprouve, en
critère d'acceptation. À l'embarquement de `KING_BUCKETS_16` (B-0020),
il tombera sur « ARCH porte une disposition que ce test ne nomme pas » :
la correction, écrite et refusée par `tests.attendus`, demande la
validation de Théo (J-2026-12-04-F).

**Le balayage d'après le `θ`** (J-2026-12-03-I, revu en
J-2026-12-03-L) : plafonds 45 (`search.rs`) et 70 (`eval.rs`) ; le
prochain balayage doit les retrouver, et ferme l'issue #353.

## Prochaines étapes

1. La pull request 357 de L-0022, fusionnée à CI verte par la session
   qui passe la main (J-2026-12-04-G).
2. T-0038 (B-0058, Syzygy) forme le prochain lot, à lui : la
   spécification d'abord, puis ses tâches d'implémentation et de mesure.
3. JA-0004 (D-0059) : ses besoins restants se découpent en tâches —
   B-0020 (seize seaux de roi, qui pose `KING_BUCKETS_16` dans
   `nnue.rs`), B-0021, B-0022, B-0023, B-0024, B-0096 —, les réseaux
   passant par une séance sur la carte de Théo (skill
   `preparer-une-seance`).
4. Le prochain balayage de mutation contre la prédiction de
   J-2026-12-03-L.
5. À chaque clôture de lot, ne pas commiter le rangement de
   C-0008@f5cf7dd7 (J-2026-11-30-W).
