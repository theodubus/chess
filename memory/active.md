<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**Passation programmée** (J-2026-12-03-N) : la pull request 354
fusionnée à CI verte, puis le lot de T-0034 dans une session neuve.

**Le balayage d'après le `θ`** (J-2026-12-03-I, revu en
J-2026-12-03-L) : plafonds 45 (`search.rs`) et 70 (`eval.rs`), le banc
à la profondeur 7 hors `#[ignore]` ; le prochain balayage doit les
retrouver, et ferme l'issue #353.

**D-0058** (J-2026-12-03-K) : B-0100 en réserve ; JA-0003 a ses deux
cases cochées, sa clôture attend le tri de la réserve.

**D-0059 validée** (J-2026-12-03-O) : l'ordre des jalons en suite,
3 → 8 → 4 → 9 → 5 ; B-0096 dans JA-0004, qui attend JA-0008 ; JA-0005
attend aussi JA-0009.

## Prochaines étapes

1. Le lot de T-0034 (B-0095, JA-0008) : l'entrée `vitesse` de
   `classes.yml`, sa spécification d'abord (J-2026-12-03-J) ; puis
   T-0035.
2. À la clôture de ce lot : le tri de la réserve, puis
   `socle close JA-0003` (D-0058).
3. Le prochain balayage de mutation contre la prédiction de
   J-2026-12-03-L.
4. À chaque clôture de lot, ne pas commiter le rangement de
   C-0008@f5cf7dd7 (J-2026-11-30-W).
