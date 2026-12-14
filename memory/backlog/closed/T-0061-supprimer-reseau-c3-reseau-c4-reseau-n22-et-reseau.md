<!-- socle: couche=backlog zone=publique -->
# T-0061 — Supprimer reseau/c3, reseau/c4, reseau/n22 et reseau/n20d, puis reseau/b23 après la fusion de L-0034

> statut : fait · origine : J-2026-12-14-C · besoin : B-0106 · pour : humain · lu : backlog@8c23395a · ref : J-2026-12-14-Q

Pour Théo, deux minutes, quand tu veux : rien n'en dépend. Ces branches
portent les réseaux de séances déjà relevées ; chacun de leurs fichiers
est sur `main`, identique, et leur provenance (le `main` et le script de
chaque réseau) est au journal, J-2026-12-14-C (D-0073).

Les cinq, depuis la fusion de la pull request de L-0034 (#388, le 14
déc. à 16 h 03), qui a porté les six fichiers de `reseau/b23` sur
`main` : `reseau/c3`, `reseau/c4`, `reseau/n22`, `reseau/n20d` et
`reseau/b23`.

Ce que tu fais : sur GitHub, [la page des branches](https://github.com/theodubus/chess/branches),
la corbeille de chacune ; ou, en ligne de commande, `git push origin
--delete reseau/c3 reseau/c4 reseau/n22 reseau/n20d reseau/b23`. Ce que
tu dois voir : `git ls-remote --heads origin 'reseau/*'` ne les liste
plus.

## Fait quand

- [x] les cinq branches sont absentes de l'origine, constaté à `git ls-remote` par l'agent
