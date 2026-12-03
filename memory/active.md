<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**L-0020** (J-2026-12-03-P, J-2026-12-03-Q) : T-0034, l'entrée
`vitesse` de `classes.yml` et `tools/src/bin/vitesse.rs`, commitée en
`c91f3b5` ; les huit runs `vitesse` lancés sur ce commit le 3 déc. à
22 h 02 et la revue adversariale tournent. Leurs résultats cochent les
critères de T-0034 et servent de premier relevé à T-0035.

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

1. L-0020 : relever les huit runs `vitesse`, traiter la revue, ouvrir
   la pull request et la fusionner à CI verte ; puis T-0035 dans le lot
   suivant.
2. À la clôture de ce lot : le tri de la réserve, puis
   `socle close JA-0003` (D-0058).
3. Le prochain balayage de mutation contre la prédiction de
   J-2026-12-03-L.
4. À chaque clôture de lot, ne pas commiter le rangement de
   C-0008@f5cf7dd7 (J-2026-11-30-W).
