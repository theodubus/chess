<!-- socle: couche=backlog zone=publique -->
# B-0064 — Faire varier le jeu du moteur face aux mêmes coups

> statut : ouvert · origine : J-2026-11-17-AI · après : B-0065 · priorité : basse · lu : backlog@c40befb4 · réserve : idée non décidée de la longue traîne, de priorité basse : B-0065 la tranche avant tout rang ; une fonction de jeu, pas de force, hors des jalons de force · trié : L-0021

Idée non décidée de la longue traîne : sa première étape est la décision
de la tester ou de l'abandonner (B-0065, D-0020, D-0021). L'agent ne s'y met pas avant.

Question de Théo, 28 oct. 2026 : « face à des mêmes coups, le bot joue
la même chose, donc il suffit d'apprendre des parties depuis le start où
le bot perd ». Une fonction de jeu, pas de force : à un fil, table vidée
par `ucinewgame`, à profondeur fixée, le moteur rejoue la même partie ;
sous pendule, les aléas de la machine l'atténuent. En liste CCRL, sans
effet : son livre impose les ouvertures. Notée « à décider par Théo »,
jamais posée.

## Satisfait quand

- [ ] l'agent a décidé de la tester ou de l'abandonner, marge contre coût (D-0021)
- [ ] si décidée : le moyen de varier choisi, et l'arbre à un fil inchangé quand il est éteint
