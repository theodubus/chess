<!-- socle: couche=decisions zone=publique -->
# ADR-0051 — Un critère de match se juge sur l'intervalle qui compte l'écart propre à chaque job

> statut : acceptée · date : 2026-12-22 · ref : J-2026-12-22-J@ed60173e, F-0022@44be8f83, F-0016@a348b13e, B-0074@0c6af753, T-0100@e59daf59 · lu : decisions@0492957b

## Contexte

`tools/mettre-en-commun.sh` calcule un intervalle depuis les seules
paires de parties, en supposant que des jobs du même match ne diffèrent
que par leur hasard. Sur les 511 jobs groupés de `match.yml` relevés de
septembre à décembre 2026, c'est faux (p = 6 × 10⁻⁵) : chaque job porte
un écart propre, d'écart-type 1,87 Elo, que ni les processus, ni le
moment, ni le modèle du runner n'expliquent (J-2026-12-22-J, F-0022).
Chaque ± à quatre jobs était donc trop étroit d'environ 18 %.

## Décision

**Un critère se juge sur l'intervalle « A LIRE »**, √(se² + τ² Σnᵢ²/N²)
avec τ = 1,87 Elo, que `mettre-en-commun.sh` imprime à côté de
l'intervalle des parties seules. Il vaut pour tout critère écrit à
partir du 22 déc. 2026, dans les deux sens : un gain, une régression, un
correctif de règle. Un verdict donne les deux intervalles.

**Le nombre de jobs compte, à parties égales** : cet écart ne se réduit
qu'en 1/k. Un match se découpe en deux fois plus de jobs deux fois plus
courts quand la place le permet : huit jobs de 1 400 rendent ± 3,2 au
lieu de ± 3,5, pour le même temps de runner à deux minutes de
construction près par job.

**Le refus d'homogénéité ne change pas** : son seuil reste celui d'un
effet unique, et il refuse donc un groupe sur sept environ (17 sur 124
sous 0,05), pas un sur vingt-deux. Un refus appelle la lecture job par
job, jamais l'annulation d'un critère tenu.

## Conséquences

- Les verdicts d'avant ne se rejugent pas en bloc. Des 85 groupes dont
  le gain ou la perte était démontré, un seul ne l'est plus à cet
  intervalle : C62 (+3,29 ± 3,06, ± 3,57), remplacé depuis par C63.
- La puissance écrite avant un match se calcule sur cet intervalle.
- τ se remesure par `tools/dispersion-matchs.py` quand les runners ou
  l'arbitre changent ; le défaire, c'est mettre `TAU` à zéro dans le
  script.
