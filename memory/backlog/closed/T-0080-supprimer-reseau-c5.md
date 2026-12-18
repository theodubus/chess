<!-- socle: couche=backlog zone=publique -->
# T-0080 — Supprimer reseau/c5

> statut : fait · origine : J-2026-12-17-AA · besoin : B-0138 · pour : humain · lu : backlog@52e906a3 · ref : J-2026-12-18-D

Pour Théo, une minute, quand tu veux : rien n'en dépend. `reseau/c5`
porte e125te, de la séance C5 ; ses trois fichiers sont sur `main`,
identiques, et sa provenance au journal (J-2026-12-17-O, D-0073).

Ce que tu fais : sur GitHub, [la page des branches](https://github.com/theodubus/chess/branches),
la corbeille de `reseau/c5` ; ou, en ligne de commande, `git push origin
--delete reseau/c5`. Ce que tu dois voir : `git ls-remote --heads origin
'reseau/*'` ne la liste plus.

## Fait quand

- [x] `reseau/c5` est absente de l'origine, constaté à `git ls-remote` par l'agent (J-2026-12-18-D)
