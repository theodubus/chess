<!-- socle: couche=backlog zone=publique -->
# T-0179 — Écrire les réglages de la campagne élargie, la LMR en fractions de pli comprise, et son état de départ

> statut : fait · origine : J-2026-12-26-U · après : T-0177 · besoin : B-0163 · lu : backlog@369b265f · ref : J-2026-12-28-A

La campagne est écrite en J-2026-12-26-U : ses grandeurs, ses plages, son budget, sa règle de fin et son attendu. Elle part du groupe de T-0177, une fois adopté.

**Pour la lancer**, le groupe adopté : `places = 4` dans la file ; un essai de chaîne, le code réglé ayant changé ; puis `spsa.yml` sur `main`, `commit`
`65d8d42a8242c078e532f12a7f21450fa3dbcb23`, `etat` `tools/spsa/elargie.txt`, vingt manches de douze jobs de 200 paires. Ce commit porte le groupe et les réglages,
`LMR_FINE` à un ; il a passé `tools/verify.sh` en entier. **Jamais `03e75fe3`**, où la revue a trouvé un bloquant (J-2026-12-26-AA).

**Pour mesurer son `θ`** : trente-six réglages font un titre de run plus long que tous ceux d'avant ; la file reconnaît ses jobs à ce titre, donc un commit qui porte le `θ` dans ses
défauts vaut mieux que `reglages_candidat`.

**Le contrôle long de son `θ`** (D-0126), écrit avant le premier job : s'il gagne à `8+0,08`, huit jobs à `60+0,6` contre le même `main`, quel que soit son point ; il entre, sauf borne haute
sous zéro.

**S'il entre** : la rustine `tools/attic/t0179-entree-du-theta.patch` l'écrit dans les défauts, sur le code du 27 déc. ; les tests qu'elle change sont nommés dans D-0129.

## Fait quand

- [x] les réglages écrits, `main` au nœud près à leurs défauts, leurs tests, la rustine à l'attic
- [x] la campagne lancée sur le groupe adopté, l'essai de chaîne passé
- [x] sa relève au journal : le `θ`, les déplacements, le coût, contre l'attendu (J-2026-12-27-D)
- [x] le `θ` en match contre `main`, son contrôle à `60+0,6` s'il gagne, et leurs verdicts — **+14,44 ± 1,80 à `8+0,08`** (J-2026-12-27-AD), **+22,40 ± 5,29 à `60+0,6`** (J-2026-12-28-A) : il entre
