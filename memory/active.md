<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**L-0021 en cours** (J-2026-12-03-U à W), sur la branche
`ccr-5f6205e9-xuhqxj`, poussée, sans pull request ouverte : ADR-0044
(« aussi vite » au jeu d'instructions du Haswell de la CCRL) ; les
recettes de Demolito, Simbelmyne et Willow visent `haswell` ; Cadie et
akimbo jouent le binaire de leur auteur, épinglé ; les cinq runs
`vitesse` relevés (J-2026-12-03-W) ; Stockfish 19 mesuré dans le
conteneur sur sa tranche de Haswell, 1,0048 (0,9652 – 1,0461)
(J-2026-12-03-V). Revue faite, son bloquant corrigé.

**Le balayage d'après le `θ`** (J-2026-12-03-I, revu en
J-2026-12-03-L) : plafonds 45 (`search.rs`) et 70 (`eval.rs`) ; le
prochain balayage doit les retrouver, et ferme l'issue #353.

## Prochaines étapes

1. Finir L-0021 : un run `vitesse` de Stockfish 19 sur runner, à sa
   tranche de Haswell — sur un EPYC 7763 sans masque, ou sur un Xeon
   6975P-C sous la sonde de J-2026-12-03-V (à porter dans le workflow, ou
   relancer jusqu'à tomber sur un 7763), la commande `compiler` disant la
   tranche jouée ; puis le relevé des huit dans `tools/README.md`
   (section `vitesse`), T-0035 et T-0036 cochées et closes, L-0021 clos
   (`--usage`), la pull request, fusionnée à CI verte.
2. B-0058 (Syzygy) à découper en tâches, en un lot à lui.
3. Le prochain balayage de mutation contre la prédiction de
   J-2026-12-03-L.
4. À chaque clôture de lot, ne pas commiter le rangement de
   C-0008@f5cf7dd7 (J-2026-11-30-W).
