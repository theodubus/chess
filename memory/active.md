<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**L-0020 clos** (J-2026-12-03-P à S) : l'entrée `vitesse` de
`classes.yml` et `tools/src/bin/vitesse.rs` ; les huit adversaires
relevés sur `ff9d08e` (J-2026-12-03-S), premier relevé de T-0035.
JA-0003 clos après le tri de la réserve.

**Le balayage d'après le `θ`** (J-2026-12-03-I, revu en
J-2026-12-03-L) : plafonds 45 (`search.rs`) et 70 (`eval.rs`), le banc
à la profondeur 7 hors `#[ignore]` ; le prochain balayage doit les
retrouver, et ferme l'issue #353.

**D-0059 validée** (J-2026-12-03-O) : l'ordre des jalons en suite,
3 → 8 → 4 → 9 → 5 ; B-0096 dans JA-0004, qui attend JA-0008 ; JA-0005
attend aussi JA-0009.

## Prochaines étapes

1. La pull request de L-0020, fusionnée à CI verte.
2. T-0035 (B-0095, JA-0008) : lire le relevé de J-2026-12-03-S — notre
   Stockfish 19 à 0,81, notre Cadie à 0,82 – 0,94, notre akimbo à 0,98
   de leurs binaires —, décider ce que vaut « aussi vite » sur un runner
   qui n'est pas la machine de la CCRL, puis reconstruire ou faire jouer
   le binaire officiel.
3. B-0058 (Syzygy) à découper en tâches, en un lot à lui, JA-0003 clos.
4. Le prochain balayage de mutation contre la prédiction de
   J-2026-12-03-L.
5. À chaque clôture de lot, ne pas commiter le rangement de
   C-0008@f5cf7dd7 (J-2026-11-30-W).
