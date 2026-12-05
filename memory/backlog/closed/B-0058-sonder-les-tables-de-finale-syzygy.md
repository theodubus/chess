<!-- socle: couche=backlog zone=publique -->
# B-0058 — Sonder les tables de finale Syzygy

> statut : fait · origine : J-2026-11-17-AI · après : B-0092 · lu : backlog@c40befb4 · réserve : décidée par Théo (D-0050), à faire quand c'est pertinent, ce qu'elle est depuis le 1er déc. (B-0092 clos) ; spécifiée le 4 déc. (ADR-0047@60cc8394) et découpée en T-0039 à T-0043, qui avancent hors des jalons, aucun ne portant une fonction de finale · trié : L-0023 · ref : J-2026-12-05-E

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

## Spécification

Écrite le 4 déc. 2026 (T-0038), dans ADR-0047@60cc8394, ce qui a été lu
dans J-2026-12-04-I@144ffa25 : `shakmaty-syzygy` 0.28.1, sans `mmap` ;
le WDL sondé dans la recherche après une remise à zéro de l'horloge des
cinquante coups, jamais en quiescence ; à la racine, le coup optimal en
DTZ pour un gain, la recherche contrôlée par la table sinon ; les scores
de table entre l'évaluation et les mats, ce qui change l'annonce d'un
score (une demande à Théo, que T-0040 attend) ; l'option `SyzygyPath` et `tbhits` ;
les dix tables à trois pièces dans les tests ; la mesure contre notre
jumeau sans tables.

Les tâches : T-0039 (les tables des tests et le pont), T-0040 (la
recherche, la racine et UCI, après la réponse de Théo), T-0041 (`match.yml` donne
les tables), T-0042 (le mécanisme), T-0043 (le match et le verdict).

## Satisfait quand

- [x] l'agent a décidé de la tester ou de l'abandonner, marge contre coût (D-0021) — tranché par Théo, à tester (D-0050)
- [x] si testée : le sondage mesuré, tables et coût d'accès compris — mesuré, refusé : le coût d'accès en vraies parties (J-2026-12-05-B, 3,1 % du temps des recherches qui sondent), puis le match à `8+0,08`, −2,64 ± 2,99 sur 11 200 parties, un job sous zéro (J-2026-12-05-E) ; le code de T-0040 reste à l'attic
