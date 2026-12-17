<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**N10r16h512 joue sur `main`** (F-0007), facteur 2,85 ; 3 455 ± 18 sur
la liste 40/15 (F-0011).

**La séance C5 est relevée** (J-2026-12-17-O) : e125te intégré sous
`reseaux/`, T-0070 close. **L-0047** (T-0079) : E1.25te contre E1.25t
(`70a5cfa`, `b523d8b`, révoqués), le match écrit avant
(J-2026-12-17-P), à lancer à la fin de la vague 8.

**L-0046** éprouvé dans une copie (J-2026-12-17-Q), **D-0085 validée**
(J-2026-12-17-S) : il entre depuis `tools/attic/l0046-couche-dense-i16.patch`.
Puis T-0071 (L-0045) sur n10r16h512l, puis T-0077.

**B-0024** (L-0044, T-0074) : vagues 1 à 7 relevées, dans leurs
attendus (J-2026-12-17-M) ; la 8 lancée à 17 h 06, fin vers 22 h 37
(J-2026-12-17-N) ; registre
`tools/b24-jobs.tsv`, 110 jobs avec données, 82 restent.

**Lichess** (B-0103) : en pause (J-2026-12-15-D).

## Prochaines étapes

1. La vague 8 relevée contre J-2026-12-17-M, et ainsi de suite jusqu'à
   192 jobs avec données (T-0074).
2. À la fin de la vague 8 : le match de T-0079 (quatre jobs) et la
   perte tenue à l'écart, la vague 9 à douze jobs (D-0004).
3. L-0046 commité depuis la rustine de l'attic, le réseau refait par
   son script, revue adversariale, puis T-0071.
4. JA-0009 pendant que JA-0004 attend : B-0120, B-0121, B-0097,
   B-0124, à découper.
5. La pull request 405 à fusionner par Théo (le hook refuse à cette
   session une tête qu'elle n'a pas poussée) ; la session de reprise
   n'ouvre la sienne qu'après.
