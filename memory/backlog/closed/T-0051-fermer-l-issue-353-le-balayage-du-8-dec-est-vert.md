<!-- socle: couche=backlog zone=publique -->
# T-0051 — Fermer l'issue #353 : le balayage du 8 déc. est vert

> statut : fait · origine : J-2026-12-08-M · besoin : B-0102 · pour : humain · lu : backlog@9bc86121 · ref : J-2026-12-09-H

Pour Théo, deux minutes, quand tu veux : rien n'en dépend. L'issue
« Mutation : régression de couverture — 2026-12-03 » signalait un
plafond de mutation dépassé ; le balayage du 8 déc. est revenu
exactement aux plafonds (`search.rs` 45, `eval.rs` 70). Ce que tu fais :
sur GitHub, fermer l'issue #353 (« Close issue », raison « completed »),
avec si tu veux le lien du run vert,
https://github.com/theodubus/chess/actions/runs/48036668373. Ou, en
ligne de commande : `gh issue close 353 --reason completed`. Ce que tu
dois voir : l'issue fermée, et aucune autre issue `Mutation` ouverte.

## Fait quand

- [x] l'issue #353 est fermée, constaté à l'API par l'agent
