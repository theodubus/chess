<!-- socle: couche=backlog zone=publique -->
# B-0057 — Mesurer Lazy SMP au-delà de deux fils, et ses variantes

> statut : ouvert · origine : J-2026-11-17-AI · priorité : basse · lu : backlog@c40befb4 · réserve : retenue, priorité basse : le jeu à plusieurs fils est la cible d'un jour de Théo (B-0090), et seule une machine à plus de deux cœurs physiques le mesure ; déclencheur : la clôture de JA-0005, le dernier jalon de force à un fil (D-0048, la version 1 CPU d'abord) ; la machine de Théo, huit cœurs, se demande alors · trié : L-0056 · ref : J-2026-12-21-AL

**Retenue au tri de B-0065** (T-0094, J-2026-12-21-AL) : retenue, priorité basse : le jeu à plusieurs fils est la cible d'un jour de Théo (B-0090), et seule une machine à plus de deux cœurs physiques le mesure ; déclencheur : la clôture de JA-0005, le dernier jalon de force à un fil (D-0048, la version 1 CPU d'abord) ; la machine de Théo, huit cœurs, se demande alors.

Lazy SMP au-delà de deux fils, et ses variantes : décalage de profondeur
entre fils, coup du meilleur fil, historiques partagés, fils gardés d'un
coup à l'autre. Pas commencées ; chacune se mesure seule. Condition : une
machine à plus de deux cœurs physiques, que les runners de GitHub n'ont
pas. Inférence de l'agent, confiance moyenne : ces variantes servent la
diversité entre fils, sous-évaluée à deux fils.

Le jeu à quatre fils, Théo l'a remis à plus tard le 9 nov. 2026 (« *on
fera ça plus tard* », J-2026-11-18-AE). Sa machine porte 8 cœurs
physiques et 16 fils, un Intel Core i7 de 11ᵉ génération, un portable
selon lui, le modèle exact à vérifier : assez pour un match à quatre fils
contre quatre, une partie à la fois. D'abord notre mise à l'échelle, 4
fils contre 1 à `8+0,08` ; puis, éventuellement, la note 4CPU de la
CCRL. Un portable peut brider sa fréquence sous une charge longue :
symétrique pour les deux moteurs, à surveiller contre une échelle
extérieure.

**Complément de T-0064** (J-2026-12-14-P) : Reckless écrit en table à
chaque montée d'α, bruite la LMR par le compte de nœuds et fait voter
l'arrêt entre fils (`12d4beb`, `0bf14a3`, `b427f0c`) : rien à un fil,
à mesurer avec plusieurs.

## Satisfait quand

- [ ] l'agent a décidé de la tester ou de l'abandonner, marge contre coût (D-0021)
- [ ] si testée : chaque variante mesurée seule, à plus de deux cœurs physiques
