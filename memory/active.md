<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**N10r16h512 joue sur `main`** (F-0007), facteur 2,85 ; 3 455 ± 18 sur
la liste 40/15 (F-0011).

**La séance C5** (T-0070) : e125te en cours chez Théo. n10r16h512l
refusé : la cause est la première couche dense en `i8` × 64, pas le
moteur (J-2026-12-17-K). ADR-0048 : `i16` × 512, n10r16h512l
requantifié depuis `raw.bin` ; **L-0046** le mène, puis T-0071 (L-0045)
se mesure sur lui, puis T-0077.

**B-0024** (L-0044, T-0074) : vagues 1 à 7 relevées, dans leurs
attendus (J-2026-12-17-M) ; la 8 écrite avant de partir ; registre
`tools/b24-jobs.tsv`, 110 jobs avec données, 82 restent.

**Lichess** (B-0103) : en pause (J-2026-12-15-D).

## Prochaines étapes

1. La vague 8 relevée contre J-2026-12-17-M, et ainsi de suite jusqu'à
   192 jobs avec données (T-0074).
2. L-0046, revu ; e125te relevé sur `reseau/c5` à son arrivée.
3. JA-0009 pendant que JA-0004 attend : B-0120, B-0121, B-0097,
   B-0124, à découper.
4. La pull request 405 à fusionner par Théo (le hook refuse à cette
   session une tête qu'elle n'a pas poussée) ; la session de reprise
   n'ouvre la sienne qu'après.
