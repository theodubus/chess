<!-- socle: couche=backlog zone=publique -->
# B-0114 — Mesurer la répétition à venir et la nulle à plus ou moins un

> statut : ouvert · origine : J-2026-12-14-J · lu : backlog@2ea3edd0

Relevé de T-0063 (J-2026-12-14-J), rang 7. Le moteur ne voit une
répétition qu'une fois jouée (`is_repetition`, bornée au dernier coup
nul), et une nulle vaut toujours zéro. Stockfish 19 (`sf_19`, commit `edb0d9db6731`) :

1. **la répétition à venir** (`Position::upcoming_repetition`,
   `src/position.cpp`, les tables « coucou » de Marcel van Kervinck),
   appelée à l'entrée de `search` et de `qsearch` (`src/search.cpp`) :
   si un coup réversible ramène une position du chemin et qu'alpha est
   sous la nulle, alpha monte à la nulle, et le nœud coupe si elle
   atteint bêta ;
2. **la nulle à plus ou moins un** (`value_draw`,
   `VALUE_DRAW − 1 + (nodes & 2)`), qui casse l'aveuglement aux triples
   répétitions ; déterministe, le compte de nœuds faisant la graine.

**Attendu**, inférence de confiance faible : +1 à +5 Elo ensemble.
**Coût** : les clés Zobrist de `cozy-chess` 0.3.4 sont privées
(`src/board/zobrist.rs`, `const ZOBRIST`) ; la table coucou se bâtit au
démarrage par la différence des `hash()` de deux plateaux qui ne
diffèrent que d'une pièce — ~150 lignes, et leurs tests contre l'oracle
de la répétition jouée. (2) tient en quelques lignes, mais **un test qui
asserte une nulle à zéro** changerait de valeur attendue : la politique
(point 2) le soumet à une demande validée, ou la variante se borne aux
nœuds intérieurs, que ces tests ne lisent pas.

**Complément de T-0064** (J-2026-12-14-P), en réserve : la correction
de l'évaluation qui apprend des répétitions à venir (Viridithas), qui
attend les tables coucou de ce besoin.

## Satisfait quand

- [x] la répétition à venir et la nulle à ±1 : passé à l'écran (skill `passer-a-l-ecran`), l'attendu écrit avant (J-2026-12-24-E)
- [ ] ce que l'écran désigne parmi la répétition à venir et la nulle à ±1 : son verdict à `8+0,08`, au journal
