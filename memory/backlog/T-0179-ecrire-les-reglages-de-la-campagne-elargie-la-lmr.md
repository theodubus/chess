<!-- socle: couche=backlog zone=publique -->
# T-0179 — Écrire les réglages de la campagne élargie, la LMR en fractions de pli comprise, et son état de départ

> statut : ouvert · origine : J-2026-12-26-U · après : T-0177 · besoin : B-0163 · lu : backlog@369b265f

La campagne est écrite en J-2026-12-26-U : ses grandeurs, ses plages, son budget, sa règle de fin et son attendu. Elle part du groupe de T-0177, une fois adopté.

**Pour la lancer** : `tools/attic/t0179-campagne-elargie.patch` sur le `main` qui porte le groupe, commitée puis révoquée d'un seul push ; `places = 4` dans la file ; un essai de
chaîne, le code réglé ayant changé ; puis `spsa.yml` sur `main`, `commit` ce SHA, `etat` `tools/spsa/elargie.txt`, vingt manches de douze jobs de 200 paires.

## Fait quand

- [x] les réglages écrits, `main` au nœud près à leurs défauts, leurs tests, la rustine à l'attic
- [ ] la campagne lancée sur le groupe adopté, l'essai de chaîne passé
- [ ] sa relève au journal : le `θ`, les déplacements, le coût, contre l'attendu
- [ ] le `θ` en match contre `main`, et son verdict
