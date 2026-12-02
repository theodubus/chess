<!-- socle: couche=backlog zone=publique -->
# B-0091 — Un job de classes.yml coupé au plafond garde son score

> statut : fait · origine : J-2026-12-01-H · lu : backlog@4cd63cae · ref : ce commit

Seize parties à l'équivalent 40/15 frôlent le plafond de 350 minutes sur
les runners lents : 5 h 33 et 5 h 37 pour deux jobs de la première vague
de T-0021, et un troisième (46540058667, Willow, EPYC 7763) coupé à
5 h 40 de jeu. fastchess n'imprime son score qu'à la fin : le résumé du
job coupé rend « aucun résultat lisible », et ses quatorze parties finies
ne se relisent qu'une à une dans le journal du job. Les adversaires de
notre force abandonnent moins tôt que ceux de la première série, et la
cadence suit la lenteur du runner : la marge ne reviendra pas seule.

## Satisfait quand

- [x] un job qui atteint son budget de temps rend quand même le score pentanomial de ses parties finies, dans son résumé, sans relecture à la main — T-0024 (J-2026-12-02-E)
