<!-- socle: couche=backlog zone=publique -->
# B-0168 — Après le prochain réseau : la suite à moyens constants, les runners gratuits et la carte de Théo

> statut : ouvert · origine : J-2026-12-27-P · lu : backlog@ed64ea7f · réserve : rien n'y sert avant que la forme du prochain entraînement soit choisie (T-0184) ; déclencheur : le prochain réseau embarqué · trié : L-0097

Théo, le 27 déc. (J-2026-12-27-P), demande ce qui améliorera encore le moteur sans des milliers de CPU ni location de GPU, une fois le backlog joué, et que ces pistes se gardent.

**Déjà ouvertes, à lire là où elles sont** : les données de Leela mêlées dès le départ (B-0053), les menaces (B-0117), les couches (B-0165), un accumulateur plus large (B-0022), les 1 600 superlots (B-0028), plusieurs fils (B-0057).

**Sans entrée jusqu'ici**, toutes à décider sur le réseau qui vient d'entrer :
1. *La boucle réseau et données* : une tranche neuve étiquetée par lui, puis un réentraînement. Le rendement baisse : à volume égal, un meilleur étiqueteur a rendu +10,15 ± 3,33 à 256 unités, +1,36 ± 2,81 à 512 (F-0009).
2. *Rélargir l'accumulateur par étapes* après des menaces, à mesure que la vitesse le permet, comme d'autres moteurs l'ont fait (J-2026-12-26-AD, J-2026-12-26-BA).
3. *La vitesse de l'inférence*, que des couches ou des menaces rouvriraient, à arbre identique, donc sans match.
4. *Une campagne SPSA* sur ce réseau : elle ne part plus d'office (J-2026-12-22-BE), elle se décide.

**Ce qui freinera** : la résolution des matchs, les runners jouant ~200 000 parties par jour (estimation) ; les nuits de la carte de Théo, si le réseau grossit ; le quota, après le 4 janvier.

## Satisfait quand

- [ ] chacune des quatre pistes a sa tâche, ou la raison écrite de ne pas la jouer, décidée sur le réseau qui vient d'entrer
