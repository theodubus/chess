<!-- socle: couche=backlog zone=publique -->
# B-0065 — Trancher les idées non décidées : les tester ou les abandonner

> statut : fait · origine : D-0020 · après : B-0044 · priorité : haute · lu : backlog@bc169f2b · réserve : le tri des idées non décidées et des déclencheurs de la réserve, hors des jalons de force ; priorité haute depuis D-0093, il se mène au premier lot sans match en attente · trié : L-0053 · ref : J-2026-12-21-AL

Les idées non décidées sont au backlog (D-0020, réponse
`idees-au-backlog`), B-0053 à B-0064 et B-0066 ; chacune attend ce sujet,
et n'est donc jamais « prête » avant d'avoir été tranchée. C'est le
verrou que l'état calcule, sans s'afficher à chaque récap comme le ferait
un sujet `pour : humain`.

Quand ce sujet devient prêt, après la mise à jour du socle, l'agent
tranche chaque idée lui-même, comme tout test (Théo, 18 nov. 2026,
D-0021) : elle vaut d'être testée si sa marge estimée vaut son coût
(ADR-0032) ; il ne demande à Théo que ce qui l'engage, sa carte, une
machine, une dépense, ou ce qui rouvrirait une décision structurante.
Une idée retenue perd ce sujet de ses `après` et prend son rang ; une idée
écartée est abandonnée, avec sa raison.

**Monté par D-0093** (la première suggestion de la revue de cap,
J-2026-12-21-T) : la condition d'avant, « quand aucun jalon ouvert n'a
de besoin prêt », n'arrivait jamais, et dix-sept besoins de la réserve
l'attendaient. Le tri porte aussi **la réserve entière** : chaque
besoin y reçoit un déclencheur qui arrive — un jalon qui l'attend, ou
un événement nommé qui survient en travaillant (un réseau embarqué, une
mesure, une version de bullet) —, ou se propose à Théo pour abandon.

## Satisfait quand

- [x] chaque idée est retenue ou abandonnée, avec sa raison ; deux proposées à l'abandon par D-0096 (J-2026-12-21-AL)
- [x] chaque besoin de la réserve a un déclencheur qui arrive, ou est proposé à l'abandon par une demande (J-2026-12-21-AL, D-0096)
