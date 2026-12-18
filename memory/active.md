<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**N10r16h512 joue sur `main`** (F-0007), facteur 2,85 ; 3 455 ± 18 sur
la liste 40/15 (F-0011).

**B-0024** (L-0044, T-0074) : vagues 1 à 12 relevées (J-2026-12-18-AG) ;
la 13, la dernière, à quatorze jobs, runs 50390920120 à 50390964666,
lancée à 22 h 21 le 18 déc., fin vers 3 h 52 le 19 (attendus :
J-2026-12-18-AF) ; registre `tools/b24-jobs.tsv`, 178 jobs avec données.
Sa relève close T-0074, inscrit l'expiration dans F-0005, close L-0044.

**L-0050 clos** (J-2026-12-18-AI) : la première couche creuse en
`vpmulld ymm` rend −5,3 % du temps d'un nœud de n10r16h512l au rejeu,
au même arbre ; n10r16h512l passe à × 0,513 des n/s du réseau qui joue
(J-2026-12-18-AH). Le changement entre, sa revue sans bloquant. Le
levier suivant : T-0087, les flottantes.

**B-0139** : la séance prête dans `main` (`tools/seance-b139.sh`) ;
**T-0088 à Théo**, le lancement (`bash tools/seance-b139.sh essai`,
puis tout, ~17 h de carte). Puis T-0084 : le relevé, la sonde des
marges, le match.

**Lichess** (B-0103) : en pause (J-2026-12-15-D).

## Prochaines étapes

1. La pull request de L-0050 fusionnée à CI verte ; la reprise à
   demander à Théo, la chaîne à sa borne (J-2026-12-18-AI).
2. La vague 13 relevée vers 3 h 52 contre J-2026-12-18-AF ; la tranche
   close (T-0074, L-0044, F-0005).
3. B-0140 : T-0087 ; JA-0009 de front : B-0120, B-0121, B-0097, B-0124.
