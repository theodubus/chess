<!-- socle: couche=backlog zone=publique -->
# T-0096 — Fermer #422 et supprimer claude/dreamy-archimedes-2kgddy

> statut : fait · origine : J-2026-12-21-AF · besoin : B-0146 · pour : humain · lu : backlog@e43798d0 · ref : J-2026-12-21-AP

Pour Théo, une minute, quand tu veux : rien n'en dépend. La pull
request #422 est remplacée par #423, au même contenu sans le correctif
du pat (D-0094, que tu as validée) ; l'agent ne peut pas la fermer, le
hook le lui refuse.

**1. Fermer #422** : sur [sa page](https://github.com/theodubus/chess/pull/422),
le bouton « Close pull request », sans la fusionner.

**2. Plus tard, si tu veux, supprimer l'ancienne branche** : sur
[la page des branches](https://github.com/theodubus/chess/branches),
la corbeille de `claude/dreamy-archimedes-2kgddy`. Le commit `f9d3d65`
que le match du pat mesure reste lisible par la tête de #422, que
GitHub garde ; l'agent le constate après l'étape 1, avant que tu
supprimes la branche.

## Fait quand

- [x] #422 est fermée sans fusion, et `git ls-remote origin refs/pull/422/head` rend encore `c18927d`, constaté par l'agent (J-2026-12-21-AP)
