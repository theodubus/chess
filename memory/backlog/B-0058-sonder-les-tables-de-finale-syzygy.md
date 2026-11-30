<!-- socle: couche=backlog zone=publique -->
# B-0058 — Sonder les tables de finale Syzygy

> statut : ouvert · origine : J-2026-11-17-AI · après : B-0065 · priorité : basse · lu : backlog@c40befb4 · réserve : idée non décidée de la longue traîne, de priorité basse : B-0065 la tranche avant tout rang ; une technique de recherche qu'aucun jalon ouvert ne porte, chiffrée de l'extérieur à quelques Elo au réseau · trié : L-0007

Idée non décidée de la longue traîne : sa première étape est la décision
de la tester ou de l'abandonner (B-0065, D-0020, D-0021). L'agent ne s'y met pas avant.

Sonder des tables de finale exactes (Syzygy) quand il reste peu de
pièces. Chiffré de l'extérieur le 13 oct. 2026, sur une question de
Théo : au réseau, Stockfish 15 n'en tirait plus que +2,7 Elo (sources
secondaires : le wiki de Stockfish, cité par chessprogramming.org).
Inférence, confiance moyenne : un réseau évalue déjà bien les finales
simples. Reporté.

## Satisfait quand

- [ ] l'agent a décidé de la tester ou de l'abandonner, marge contre coût (D-0021)
- [ ] si testée : le sondage mesuré, tables et coût d'accès compris
