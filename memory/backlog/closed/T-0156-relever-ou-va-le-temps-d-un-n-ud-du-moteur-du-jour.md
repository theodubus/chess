<!-- socle: couche=backlog zone=publique -->
# T-0156 — Relever où va le temps d'un nœud du moteur du jour, et ce que chaque levier d'inférence pourrait rendre

> statut : fait · origine : D-0114 · besoin : B-0157 · après : T-0155 · lu : backlog@a97fc6c3 · ref : J-2026-12-25-G

Un profil du moteur du jour, au rejeu avec le réseau : la mise à jour des accumulateurs, la couche de sortie, la génération et le tri des
coups, la table, le reste. Chaque part se confirme par un doublement à arbre identique, un coût marginal donc un minorant (`AGENTS.md`).

Il sert d'abord à choisir le réseau : ce qu'il faudrait gagner par nœud pour que la largeur, les menaces ou les couches passent, et si un
levier connu peut le rendre (la voie AVX-512 de B-0070 comprise).

**Les menaces** (B-0117) se mesurent aussi sur un accumulateur plus étroit, 384 puis 256 unités, par
`tools/attic/b0117-menaces-poids-nuls.patch` : Stockfish a payé les siennes en ramenant le sien de 3 072 à 1 024 (J-2026-12-22-Q).

## Fait quand

- [x] la part de chaque poste au journal, avec sa méthode et son incertitude
- [x] pour la largeur, les menaces et les couches : le temps à regagner, et le levier qui le rendrait ou son absence
