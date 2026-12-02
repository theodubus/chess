<!-- socle: couche=backlog zone=publique -->
# B-0061 — Ajouter l'option MultiPV

> statut : ouvert · origine : J-2026-11-17-AF · après : B-0065 · priorité : basse · lu : backlog@c40befb4 · réserve : idée non décidée de la longue traîne, de priorité basse : B-0065 la tranche avant tout rang ; une option d'analyse, sans Elo, hors des jalons de force · trié : L-0014

Idée non décidée de la longue traîne : sa première étape est la décision
de la tester ou de l'abandonner (B-0065, D-0020, D-0021). L'agent ne s'y met pas avant.

L'option UCI `MultiPV`, une option d'analyse, sans Elo : proposée par
Théo le 2 oct. 2026, « pas tout de suite ». Ce qui a été écrit avant
d'écrire une ligne, au journal (J-2026-11-17-AI) : défaut 1, l'arbre
inchangé au nœud près ; k plafonné au nombre de coups légaux ; les lignes
2 et suivantes n'écrivent pas l'entrée de la racine dans la table.

## Satisfait quand

- [ ] l'agent a décidé de la tester ou de l'abandonner, marge contre coût (D-0021)
- [ ] si décidée : l'option écrite, et l'arbre de `MultiPV 1` identique au nœud près
