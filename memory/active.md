<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**L-0011 (T-0021, B-0088, JA-0002)** : la première vague relevée
(J-2026-12-01-H), akimbo 3 416 ± 37, Texel 3 485 ± 30, Stockfish 19
3 478 ± 55, en désaccord, rien encore dans F-0011. La série Willow
relancée derrière son filtre, cinq jobs lancés de 6 h 42 à 7 h 03, heure
de Paris (J-2026-12-01-E). **Validé ensuite** (D-0049, D-0050) : les
tables de finales dans le banc (B-0092, T-0023, pas encore commencée),
l'étalonnage Texel contre akimbo sans elles et avec. L'agent fusionne ses
pull requests par `gh api` (D-0041).

## Prochaines étapes

1. Relever la série Willow vers 10 h 40 à 13 h (un job coupé se relit
   partie par partie, B-0091) ; puis F-0011 par adversaire, B-0089.
2. Un lot neuf pour T-0023 : les tables Syzygy à 3, 4 et 5 pièces dans
   `.github/workflows/classes.yml`, un essai de la chaîne (`tbhits`).
3. Quand le balayage de mutation laisse la place sous seize jobs :
   l'étalonnage Mr Bob contre Demolito (J-2026-11-30-Y), et Texel contre
   akimbo sans les tables puis avec, l'attendu écrit avant.
4. À chaque clôture de lot, ne pas commiter le rangement de C-0008@f5cf7dd7
   (J-2026-11-30-W).
