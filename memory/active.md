<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**N10r16h512 joue sur `main`** (F-0007), facteur 2,85 ; 3 455 ± 18 sur
la liste 40/15 (F-0011).

**La séance C5 tourne** (J-2026-12-16-A) : `tools/seance-c5.sh` entraîne
n10r16h512l puis e125te, lancée par Théo le 16 déc. au matin (T-0070),
~26 à 30 h de carte. Avant le match du réseau à couches : T-0071, T-0075,
la sonde des marges.

**B-0024** (L-0044, T-0074) : vagues 1 à 4 relevées (J-2026-12-16-R),
toutes dans leurs attendus ; la 5 lancée à 21 h 59, fin vers 3 h 31 le
17 déc. (J-2026-12-16-S) ; le registre `tools/b24-jobs.tsv`. 130 jobs
avec données restent, la vague 5 comprise.

**T-0071** (L-0045) : le produit creux, confronté au dense au bit près,
hors du chemin qui joue, sous `cfg(test)` (J-2026-12-16-P) ; à la sonde, 39 % du
dense, sur des activations qui ne décident rien. Il se mesure sur
n10r16h512l ; T-0077 après lui.

**Lichess** (B-0103) : en pause (J-2026-12-15-D).

## Prochaines étapes

1. L-0044, vers 3 h 31 le 17 déc. : la vague 5 relevée contre
   J-2026-12-16-R, la 6 lancée (dès la 5 finie), et ainsi de suite
   jusqu'à 192 jobs avec données (T-0074).
2. Les réseaux de C5 relevés à leur arrivée sur `reseau/c5`.
3. À l'arrivée de n10r16h512l : T-0071, le rejeu du produit creux
   (`80cca23`) contre le dense sur son réseau, sa part d'activations
   nulles ; s'il rend du temps, `evaluate` l'appelle. Puis T-0077.
4. JA-0009 pendant que JA-0004 attend : B-0120, B-0121, B-0097,
   B-0124, à découper.
