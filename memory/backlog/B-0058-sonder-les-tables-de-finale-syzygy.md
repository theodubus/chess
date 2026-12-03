<!-- socle: couche=backlog zone=publique -->
# B-0058 — Sonder les tables de finale Syzygy

> statut : ouvert · origine : J-2026-11-17-AI · après : B-0092 · lu : backlog@c40befb4 · réserve : décidée par Théo (D-0050), à faire quand c'est pertinent ; sa condition est remplie depuis le 1er déc., le banc donnant les tables comme la CCRL (B-0092 clos) : JA-0003 se clôt avec L-0020 : elle se découpe en tâches maintenant, en un lot à elle sur le moteur, qui peut courir pendant les runs de T-0035, aucun jalon ne portant une fonction de finale · trié : L-0020

Décidée par Théo le 1er déc. 2026 (D-0050) : priorité remontée, « à
faire quand c'est pertinent ». Elle l'est quand le banc de
`.github/workflows/classes.yml` donne les tables comme la CCRL (B-0092) :
ce que notre moteur y perd, sans elles, se mesure alors.

Sonder des tables de finale exactes (Syzygy) quand il reste peu de
pièces. Chiffré de l'extérieur le 13 oct. 2026, sur une question de
Théo : au réseau, Stockfish 15 n'en tirait plus que +2,7 Elo (sources
secondaires : le wiki de Stockfish, cité par chessprogramming.org).
Inférence, confiance moyenne : un réseau évalue déjà bien les finales
simples. Reporté.

## Satisfait quand

- [x] l'agent a décidé de la tester ou de l'abandonner, marge contre coût (D-0021) — tranché par Théo, à tester (D-0050)
- [ ] si testée : le sondage mesuré, tables et coût d'accès compris
