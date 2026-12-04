<!-- socle: couche=backlog zone=publique -->
# T-0040 — Le sondage Syzygy dans la recherche, à la racine et dans UCI

> statut : fait · origine : J-2026-12-04-J · après : T-0039, D-0060 · besoin : B-0058 · lu : backlog@c73946d7 · ref : ce commit

Le cœur d'ADR-0047@60cc8394 (points 3 à 6), **après la réponse de Théo à
D-0060@e499aeeb** : sans elle, rien ne se commite qui change
`le_seuil_de_mat_est_une_borne_stricte`. Refusée, le point 4 d'ADR-0047
se récrit d'abord (les scores de table sous `MATE_THRESHOLD`, avec les
gardes de plus), et la tâche part sans toucher au test.

Dans `engine/src/search.rs` : le sondage WDL dans `search_node` (hors
racine, hors recherche singulière, profondeur ≥ 1, après la coupure par
la table, avant l'évaluation statique), la mise en table à
`depth + 6` bornée par `MAX_DEPTH`, la coupure ; à la racine dans les
tables, le coup de `best_move` sans recherche pour un gain, la recherche
puis le contrôle par la table pour une nulle ou une perte ;
`Score::from_internal` ; `tbhits` compté et sommé comme les nœuds. Dans
`engine/src/uci.rs` : `option name SyzygyPath type string default
<empty>`, ses réponses en `info string`, `tbhits` dans les lignes `info`
avec des tables seulement. Le commit qui sera mesuré est celui-ci : il
se fusionne puis se révoque aussitôt (T-0043).

## Fait quand

- [x] D-0060 est répondue ; validée, la troisième assertion de `le_seuil_de_mat_est_une_borne_stricte` change comme elle le dit, deux assertions s'ajoutent (29 871 en centièmes, 29 872 en mat), et aucune autre valeur attendue ne change
- [x] avec les tables des tests, sur des positions exécutées : une position à quatre pièces où seule une prise mène à un gain de table est jouée avec un score de la plage de table et `tbhits` non nul ; une position de KQvK à la racine rend le coup de `best_move` sans nœud cherché, et `go infinite` comme `go ponder` attendent encore `stop` ou `ponderhit` ; le contrôle de la racine remplace un coup qui perdrait une nulle (testé sur sa fonction)
- [x] l'option est annoncée, charge un dossier en le disant, refuse un dossier sans table en gardant les tables d'avant, se vide par `<empty>` ; `tbhits` n'apparaît qu'avec des tables ; deux recherches à un fil sur la même position, après `ucinewgame`, rendent les mêmes nœuds ; à deux fils avec des tables, un coup légal et un arrêt
- [x] sans tables : `bench` rend 85 436 nœuds, l'empreinte des quatre systèmes ne change pas, et `tools/timing.sh` ne montre pas de ralentissement
- [x] `pages.yml` passe sur la pull request (la couche UCI suivie dans `ui/wasm/src/lib.rs` si son contrôle l'exige)
- [x] `AGENTS.md` porte les invariants neufs (la plage des scores de table, le coup de table à la racine, les conditions du sondage), `README.md` l'option, F-0010 le bonus de profondeur comme réglage ouvert
