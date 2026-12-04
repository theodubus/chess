<!-- socle: couche=backlog zone=publique -->
# L-0025 — Lot L-0025 : le sondage Syzygy dans la recherche, à la racine et dans UCI (T-0040)

> statut : fait · origine : J-2026-12-04-P · après : L-0024, T-0040 · lu : backlog@222a3edf · utilisation-début : 1 %, 21 % · ref : ce commit · utilisation-fin : 63 %, 29 %

Le cœur d'ADR-0047, une seule tâche : T-0040, prête depuis la clôture de
L-0024 et la validation de D-0060. Le pont `engine/src/syzygy.rs` est
appelé par la recherche (`engine/src/search.rs` : le sondage WDL dans
`search_node`, le coup de table à la racine, `Score::from_internal`,
`tbhits`) et par UCI (`engine/src/uci.rs` : l'option `SyzygyPath`,
`tbhits` dans les lignes `info`), avec ses tests, `AGENTS.md`,
`README.md` et F-0010. T-0041, prête aussi, touche les workflows et
non le moteur : elle forme le lot suivant si la session le permet.

## Revues

### Passe 1 — 2026-12-04

Commits : fb7de1d..b2af98a

- Bloquant : la futilité inverse et le coup nul passaient le plafond d'une perte de table sous la fenêtre d'une re-recherche PV — classé écarté par le relecteur, reclassé bloquant : il contredit l'invariant que le lot écrit (« Sans coupure, le verdict borne le nœud »)
- Ouvre : rien
