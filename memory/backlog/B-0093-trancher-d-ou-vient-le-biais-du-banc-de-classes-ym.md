<!-- socle: couche=backlog zone=publique -->
# B-0093 — Trancher d'où vient le biais du banc de classes.yml : −57 ± 33 sur Mr Bob contre Demolito, une compression des écarts ou un effet de la paire

> statut : ouvert · origine : J-2026-12-02-A · lu : backlog@e2fc779f · réserve : D-0051 ne paie que le comptage gratuit, fait (J-2026-12-02-F) ; l'étalonnage sur un livre équilibré, ~50 à 60 h de runner, revient si une décision dépend de l'Elo absolu à mieux que la marge des adversaires proches, la règle de F-0011 tenant la lecture en attendant · trié : L-0014

**Le comptage** (T-0026, J-2026-12-02-F) : chaque paire jouée sur le
banc donne aux blancs de 59,5 à 74,7 %, 68,7 % sur 945 parties ; Mr Bob
contre Demolito, à 65,1 %, n'y est pas singulier. La compression reste
plausible pour tout le banc, non mesurée ; F-0011 ne lit plus de chiffre
absolu qu'à moins de ~100 de l'estimation.

**Le constat** (J-2026-12-02-A) : l'étalonnage Mr Bob 1.3.0 contre
Demolito 2021-10-04, 102 paires à l'équivalent 40/15 du runner, rend
+101,6 ± 29,3 Elo pour Mr Bob quand la liste 40/15 de la CCRL en donne
+159 ± 15 : le banc est à **−57 ± 33** de la liste pour la paire, hors de
sa marge, alors que l'étalonnage Texel contre akimbo, sur un écart de
liste de +7, le mettait à −15 ± 33 (J-2026-12-01-U). Deux étalonnages ne
séparent pas trois lectures : **une compression des écarts** (l'écart
mesuré vaut ~0,64 ± 0,19 fois celui de la liste, ce qu'un écart de +7 ne
peut pas montrer), un décalage commun à toutes les paires, ou un effet
propre à Mr Bob contre Demolito.

**Ce qui rend la compression plausible, sans la mesurer** : le livre. Les
blancs y ont marqué 65,1 % (114 gains des blancs, 52 des noirs, 39
nulles sur 205 parties), contre 54,7 % sur toute la CCRL, et 41 des 55
paires à un point sont deux gains des blancs : chaque moteur gagne la
partie où il a les blancs, quelle que soit sa force, et le score se
tasse vers 50 %. La CCRL joue des livres généraux de douze coups au plus ;
`tools/book.epd`, huit demi-coups au hasard filtrés à ± 80 centièmes par
l'évaluation faite main (`tools/README.md`, « Le livre d'ouvertures »).
Les autres candidats : l'écart de la liste est un écart de pool, Mr Bob
1.3.0 n'ayant jamais joué Demolito à la CCRL (sa page lue le 2 déc.) ; et
l'équivalence de cadence.

**Ce qu'il touche** : F-0011, dont les estimations loin de leur
adversaire (akimbo, Stockfish 19, la première série) bougeraient sous
une compression ; et toute lecture d'Elo absolu par `classes.yml`. Les
mesures entre jumeaux de `match.yml` jouent le même livre, sans que ce
besoin les mette en cause : un écart entre jumeaux garde son signe sous
une compression.

**La spécification n'est pas tranchée** : la question d'intention se
pose d'abord à Théo, dans la conversation. Pistes, de la moins chère à
la plus chère : la part des blancs et des paires « deux gains des
blancs » dans les journaux déjà joués (Texel contre akimbo, les deux
séries), sans un job ; puis l'étalonnage Mr Bob contre Demolito rejoué
sur un livre général équilibré, ~50 à 60 heures de runner pour 200
parties, la marge écrite avant.

## Satisfait quand

- [ ] une mesure dit si le banc comprime les écarts de la liste ou si l'effet tient à la paire, et F-0011 le dit
- [ ] si le banc comprime : `classes.yml` mesure dans des conditions où un étalonnage retrouve l'écart de la liste dans sa marge, ou F-0011 porte la correction avec sa marge
