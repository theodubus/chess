<!-- socle: couche=backlog zone=publique -->
# B-0137 — L'issue #385 du cliquet de mutation se ferme : le balayage du 15 déc. 2026 est vert

> statut : fait · origine : J-2026-12-15-AE · lu : backlog@1c108ba4 · réserve : une action que le hook réserve à Théo, sans lot de l'agent · trié : L-0043 · ref : J-2026-12-16-D

L'issue #385, ouverte par le job `Verdict` le 13 déc. quand `search.rs`
(48 contre 45) et `eval.rs` (75 contre 70) dépassaient leurs plafonds
après le θ de la seconde campagne SPSA, n'a plus d'objet : les plafonds
ont été relevés le 14 déc., chacun avec sa raison (`2c12d1e`), et le
balayage planifié du 15 déc. (run 49618860779) rend `search.rs` 48 et
`eval.rs` 75, chacun à son plafond, 136 survivants en tout, `Verdict` en
succès (J-2026-12-15-AE). Le hook refuse à l'agent la fermeture d'une
issue, une action externe que la politique (point 4) réserve à Théo :
comme pour #353 (B-0102), elle lui revient.

## Satisfait quand

- [x] l'issue #385 est fermée, et aucune autre issue `Mutation` n'est ouverte
