<!-- socle: couche=backlog zone=publique -->
# B-0156 — L'état redemande à l'humain, à chaque démarrage, une branche que le backlog dit gardée

> statut : fait · origine : J-2026-12-24-W · pour : socle · lu : backlog@3980583e · ref : ce commit

L'agent a décidé de garder une branche distante, et le backlog dit pourquoi et ce qui la ferait supprimer.
Sans activité depuis sept jours, elle sort pourtant à chaque démarrage sous « ce qui revient à l'humain » :

```text
action : examiner la branche distante `proto/essai` : 1 commit(s) absents de la branche par défaut, sans activité
depuis 7 jours ; la livrer par une pull request si son travail sert, sinon la supprimer
```

L'agent l'a donc redemandé à l'humain, qui a répondu que c'était à l'agent de le savoir, puisqu'il l'avait
décidé. Attendu : une branche dont la mémoire dit qu'elle se garde n'est plus une action de l'humain.
Aujourd'hui, seule la clé `[human] keep_branches` de la politique la ferait taire, et l'agent n'écrit pas ce
fichier. Proposé : que l'agent puisse déclarer dans la mémoire une branche gardée, avec sa raison et ce qui la
ferait supprimer, et que l'état ne la redise plus à l'humain tant que cette raison tient.

Vu avec le socle 0.5.0.

## Satisfait quand

- [x] l'humain a envoyé l'issue
