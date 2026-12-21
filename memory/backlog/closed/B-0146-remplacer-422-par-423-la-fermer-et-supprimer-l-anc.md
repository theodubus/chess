<!-- socle: couche=backlog zone=publique -->
# B-0146 — Remplacer #422 par #423 : la fermer, et supprimer l'ancienne branche

> statut : fait · origine : J-2026-12-21-AF · lu : backlog@e43798d0 · ref : D-0094, J-2026-12-21-AD, J-2026-12-21-AP · réserve : une action de Théo, que rien n'attend ; déclencheur : sa fermeture de #422 (T-0096) · trié : L-0056

D-0094, validée par Théo (J-2026-12-21-AD), remplace #422, dont la CI
ne pouvait plus passer, par #423, au même arbre sans le correctif du
pat ni sa révocation (J-2026-12-21-AF). Il reste à fermer #422, que le
hook refuse à l'agent (action externe), et à supprimer quand Théo veut
`claude/dreamy-archimedes-2kgddy`, sans que `f9d3d65`, le commit que
le match de T-0092 mesure, cesse d'être atteignable.

## Satisfait quand

- [x] #422 est fermée, et `refs/pull/422/head` reste servi par l'origine, constaté à `git ls-remote` par l'agent (J-2026-12-21-AP)
