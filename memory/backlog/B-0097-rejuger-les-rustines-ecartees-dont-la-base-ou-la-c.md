<!-- socle: couche=backlog zone=publique -->
# B-0097 — Rejuger les rustines écartées dont la base ou la cadence a changé depuis leur verdict

> statut : ouvert · origine : J-2026-12-02-Q · lu : backlog@8ef7e294

`tools/attic/README.md` garde ~99 rustines, chacune avec son verdict, sa
date et sa cadence. Beaucoup ont été jugées à `1+0,01`, sur l'évaluation
faite main, ou sur un réseau deux fois moins large que celui qui joue ;
un verdict appartient à sa base autant qu'à sa cadence. Le cache des
recalculs vient de le montrer : rejeté à 256 unités et quatre seaux, il
rend −2,28 % de temps à 512 et dix (J-2026-12-02-O). Théo, D-0055.

La démarche, de la moins chère à la plus chère : classer chaque rustine
écartée par ce qui a changé depuis son verdict (la cadence, l'évaluation
qui joue, la base de recherche, la mécanique qu'elle visait) et par sa
marge d'alors ; repasser les mieux placées à l'écran (skill
`passer-a-l-ecran`), des minutes de rejeu ; ne payer le match (skill
`lancer-un-match`), ou le rejeu de temps pour une optimisation pure, que
pour celles qui y passent, l'attendu écrit avant.

## Satisfait quand

- [ ] chaque rustine écartée de l'attic est classée par ce qui a changé depuis son verdict, le classement écrit
- [ ] les mieux placées sont repassées à l'écran, et celles qui y passent ont leur verdict à `8+0,08` ou au rejeu ; la colonne de l'attic le dit
