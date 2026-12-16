<!-- socle: couche=backlog zone=publique -->
# T-0076 — Fermer l'issue #385 : le balayage du 15 déc. est vert

> statut : fait · origine : J-2026-12-15-AE · besoin : B-0137 · pour : humain · lu : backlog@1c108ba4 · ref : J-2026-12-16-D

Pour Théo, deux minutes, quand tu veux : rien n'en dépend. L'issue
« Mutation : régression de couverture — 2026-12-13 » signalait deux
plafonds de mutation dépassés ; ils ont été relevés le 14 déc. avec leur
raison, et le balayage du 15 déc. est revenu exactement à eux
(`search.rs` 48, `eval.rs` 75). Ce que tu fais : sur GitHub, fermer
l'issue #385 (« Close issue », raison « completed »), avec si tu veux le
lien du run vert,
https://github.com/theodubus/chess/actions/runs/49618860779. Ou, en
ligne de commande : `gh issue close 385 --reason completed`. Ce que tu
dois voir : l'issue fermée, et aucune autre issue `Mutation` ouverte.

L'issue : [#385](https://github.com/theodubus/chess/issues/385).

## Fait quand

- [x] l'issue #385 est fermée, constaté à l'API par l'agent
