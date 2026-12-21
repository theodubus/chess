<!-- socle: couche=backlog zone=publique -->
# B-0064 — Faire varier le jeu du moteur face aux mêmes coups

> statut : abandonné · origine : J-2026-11-17-AI · après : D-0096 · priorité : basse · lu : backlog@c40befb4 · ref : J-2026-12-21-AL, D-0096, J-2026-12-21-AO

**Proposée à l'abandon au tri de B-0065** (T-0094, J-2026-12-21-AL),
par D-0096 : une question de Théo, sans Elo, notée « à décider par Théo » ;
elle attend sa réponse.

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

**Abandonné** par D-0096, validée par Théo le 21 déc. (J-2026-12-21-AO) : la variation du jeu face aux mêmes coups, une fonction de jeu sans gain d'Elo.
