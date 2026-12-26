<!-- socle: couche=backlog zone=publique -->
# B-0062 — Dépenser selon l'écart des deux pendules

> statut : ouvert · origine : J-2026-11-17-AI · priorité : basse · lu : backlog@c40befb4 · réserve : retenue, priorité basse : la conduite du temps compte dans la force visée (C-0019@4263f5d2) ; le signal est petit, et il se mesure contre le parent de `ebe93ad`, jamais contre soi-même ; déclencheur : le verdict de B-0131 (JA-0005), la pendule mesurée selon la cadence · trié : L-0085 · ref : J-2026-12-21-AL

**Retenue au tri de B-0065** (T-0094, J-2026-12-21-AL) : retenue, priorité basse : la conduite du temps compte dans la force visée (C-0019@4263f5d2) ; le signal est petit, et il se mesure contre le parent de `ebe93ad`, jamais contre soi-même ; déclencheur : le verdict de B-0131 (JA-0005), la pendule mesurée selon la cadence.

Dépenser le temps selon l'écart des deux pendules. Écran passé :
petit, signe inconnu, l'écart dépasse 20 % sur 1,6 % des coups. Même
famille que l'allocation inégale, autre signal, et un signal que
l'auto-jeu annule (l'écart signé y est nul) : il se mesure contre le
parent de `ebe93ad`, jamais contre soi-même.

**Un fait neuf** (J-2026-12-26-BA) : Caissa `eee9530` dépense moins quand elle est en retard à la pendule, jamais plus en avance, et y gagne contre elle-même, +5,62 ± 3,34 à `10+0`, +3,97 ± 2,36 à
`8+0,08`. Un candidat contre sa référence creuse donc l'écart que l'auto-jeu annule. Écrite en T-0188.

## Satisfait quand

- [ ] l'agent a décidé de la tester ou de l'abandonner, marge contre coût (D-0021)
- [ ] si testée : le match conditionnel, jamais contre soi-même
