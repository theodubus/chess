<!-- socle: couche=backlog zone=publique -->
# B-0152 — Remesurer la pendule au réseau qui joue : le temps jeté, les probabilités par classe de stabilité, puis les échéances douces

> statut : fait · origine : J-2026-12-23-Y · lu : backlog@eeb1c8a0 · ref : ce commit

Première suggestion de la troisième revue de cap, retenue par Théo (D-0105).
La pendule n'a pas changé depuis C26, le 25 sept. (`e95a4578`), trois jours
avant le premier réseau : l'échelle des échéances douces (`SOFT_PERMILLE`,
`engine/src/search.rs`) est proportionnelle à la probabilité qu'une itération
de plus change le coup, 26,1, 12,7, 7,3 et 3,7 % par classe de stabilité,
relevée le 24 sept. sur l'évaluation faite main. Depuis sont entrés le réseau,
deux `θ` et la table dans la quiescence. SPSA ne la règle pas, et elle ne
s'écrante pas au rejeu.

**Attendu**, inférence de confiance faible : quelques Elo, pas un second C24
(+44,64 ± 6,24). Ce qui me donnerait tort : des probabilités inchangées et peu
de temps jeté.

**L'ordre** : la mesure d'abord (T-0122), puis B-0127 et B-0122, qui récrivent
les mêmes échéances, chacun sur la pendule que le précédent laisse. La mesure
du mécanisme à 3+2 (T-0127, B-0131) n'attend rien.

## Satisfait quand

- [x] le temps jeté et les probabilités par classe de stabilité, mesurés sur le moteur du jour, au journal, contre ceux du 24 sept. (J-2026-12-23-AJ)
- [x] les échéances douces recalées et leur verdict à `8+0,08`, ou la raison écrite de ne pas y toucher : recalées, elles ne gagnent rien (J-2026-12-23-AJ)
