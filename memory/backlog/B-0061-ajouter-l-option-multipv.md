<!-- socle: couche=backlog zone=publique -->
# B-0061 — Ajouter l'option MultiPV

> statut : ouvert · origine : J-2026-11-17-AF · après : D-0096 · priorité : basse · lu : backlog@c40befb4 · réserve : une option d'analyse, sans Elo, hors des jalons de force ; proposée à l'abandon par D-0096 (la proposition de Théo du 2 oct.), déclencheur : sa réponse · trié : L-0056 · ref : J-2026-12-21-AL

**Proposée à l'abandon au tri de B-0065** (T-0094, J-2026-12-21-AL),
par D-0096 : une proposition de Théo, sans Elo ; elle attend sa réponse.

L'option UCI `MultiPV`, une option d'analyse, sans Elo : proposée par
Théo le 2 oct. 2026, « pas tout de suite ». Ce qui a été écrit avant
d'écrire une ligne, au journal (J-2026-11-17-AI) : défaut 1, l'arbre
inchangé au nœud près ; k plafonné au nombre de coups légaux ; les lignes
2 et suivantes n'écrivent pas l'entrée de la racine dans la table.

## Satisfait quand

- [ ] l'agent a décidé de la tester ou de l'abandonner, marge contre coût (D-0021)
- [ ] si décidée : l'option écrite, et l'arbre de `MultiPV 1` identique au nœud près
