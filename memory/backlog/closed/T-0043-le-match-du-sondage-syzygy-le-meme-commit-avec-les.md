<!-- socle: couche=backlog zone=publique -->
# T-0043 — Le match du sondage Syzygy : le même commit avec les tables contre lui-même sans, et le verdict

> statut : fait · origine : J-2026-12-04-J · après : T-0042 · besoin : B-0058 · lu : backlog@c73946d7 · ref : J-2026-12-05-E

L'effet du sondage, ADR-0047@60cc8394 point 8 : le commit de T-0040,
fusionné puis révoqué aussitôt, avec les tables contre lui-même sans
elles, par `match.yml` et l'entrée de T-0041. Skills `lancer-un-match`
puis `rendre-un-verdict`. Puis ce que la fusion change au banc :
`classes.yml` donnera les tables à notre moteur.

## Fait quand

- [x] écrits avant de lancer : l'attendu, la cadence (`8+0,08` sauf si T-0042 dit autrement), la longueur fixe (quatre jobs, ± 3,1 à 4,0 selon F-0016, ou ce que T-0042 dimensionne), la puissance, et le critère — fusion sauf si la borne haute de l'intervalle est sous zéro, sur chaque job comme sur l'ensemble — J-2026-12-05-C : quatre jobs à `8+0,08`, ± 3,1 à 4,0
- [x] un job de `classes.yml` en essai sur ce commit, tables données, passe la sonde de notre moteur (`tbhits` non nul sur sa position à six pièces) — run 47461808067, 112 `tbhits` (J-2026-12-05-C)
- [x] les jobs relevés et mis en commun par `tools/mettre-en-commun.sh`, le verdict au journal, la révocation révoquée ou non selon le critère — J-2026-12-05-E : −2,64 ± 2,99 sur 11 200 parties à `8+0,08`, le job 47467356510 sous zéro (−6,70 ± 6,05), refusé ; la révocation `303a5d3` reste
- [x] fusionné : F-0011 dit qu'à partir de ce commit `classes.yml` donne les tables à notre moteur, F-0010 reçoit les réglages du sondage — la profondeur minimale et la quiescence, avec leurs bornes de J-2026-12-05-B, du détail archivé au journal pour tenir le budget —, et B-0058 a sa seconde case cochée — sans objet : refusé, rien n'est fusionné (J-2026-12-05-E)
