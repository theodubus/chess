<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**L-0021 clos, JA-0008 clos** (J-2026-12-04-B et C), sur la branche
`ccr-42d8e1cd-lc6uo6` : le banc de `classes.yml` au jeu d'instructions
du Haswell de la CCRL (ADR-0044, ADR-0045) ; Cadie, akimbo et
Stockfish 19 jouent le binaire de leur auteur, Stockfish 19 sous le
masque de `tools/masque-haswell.c`, sa tranche contrôlée avant de jouer
(ADR-0046) ; le relevé des huit dans `tools/README.md`. Un job de
Stockfish 19 sur un runner à AVX-512 qui ne masque pas refuse en une
minute : le relancer.

**Le balayage d'après le `θ`** (J-2026-12-03-I, revu en
J-2026-12-03-L) : plafonds 45 (`search.rs`) et 70 (`eval.rs`) ; le
prochain balayage doit les retrouver, et ferme l'issue #353.

## Prochaines étapes

1. La pull request 356 de L-0021, fusionnée à CI verte par la session
   qui passe la main (J-2026-12-04-D).
2. JA-0004, le prochain jalon (D-0059) : T-0037 (B-0072,
   `candidat-reseau.py`, sans la carte de Théo) forme le prochain lot ;
   ses autres besoins se découpent ensuite, les réseaux passant par une
   séance sur sa carte (skill `preparer-une-seance`).
3. B-0058 (Syzygy) à découper en tâches, en un lot à lui.
4. Le prochain balayage de mutation contre la prédiction de
   J-2026-12-03-L.
5. À chaque clôture de lot, ne pas commiter le rangement de
   C-0008@f5cf7dd7 (J-2026-11-30-W).
