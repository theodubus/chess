<!-- socle: couche=backlog zone=publique -->
# B-0170 — La fusion autorisée par le hook en mode automatique (note 2026-12-26-e) ne se déclenche jamais sur un dépôt dont la CI a des travaux sautés : controles_reussis exige « success » partout, et un travail réservé aux pull requests ou à la branche par défaut est « skipped » sur chaque commit

> statut : fait · origine : J-2026-12-27-AI · pour : socle · lu : backlog@92578cdd · ref : ce commit

**Ce que le projet faisait** : fusionner la pull request de l'agent, en session cloud et en mode automatique, sous une politique qui le permet, CI finie et sans échec.

**Attendu**, d'après la note 2026-12-26-e : le hook autorise lui-même la commande du guide, sans rien demander à l'humain.

**Ce qui s'est passé** : le juge de Claude Code a refusé la fusion, dans deux sessions de suite, et l'humain a dû l'autoriser à la main.

**La cause, lue dans le code** : `controles_reussis` (`state.py`) rend faux dès qu'un travail n'est pas « success », un travail sauté compris. Or un workflow lancé à la fois sur `push` et sur `pull_request`, dont des travaux portent un `if:` qui les réserve aux pull requests, laisse ces travaux « skipped » sur le commit de chaque pull request :

```yaml
on: [push, pull_request]
jobs:
  systemes:
    if: github.event_name == 'pull_request'
```

Sur un tel dépôt, le hook se tait donc à chaque fusion, et la note n'a aucun effet. Rien ne le dit : ni la trace, ni l'état.

**Pistes** : compter « skipped » et « neutral » comme passés, ce que GitHub fait pour ses propres contrôles exigés, un travail sauté parce qu'un autre a échoué restant arrêté par cet échec ; et dire à l'agent pourquoi le hook s'est tu.

**Un second point, plus petit** : la forme reconnue veut `-f sha=…` avant `-f merge_method=…`. L'ordre inverse, que GitHub accepte, fait taire le hook sans un mot ; c'est la commande que l'agent avait écrite.

Vu avec le socle 0.6.0.

## Satisfait quand

- [x] l'humain a envoyé l'issue
