<!-- socle: couche=backlog zone=publique -->
# B-0174 — Un commit fait pendant qu'un push se vérifie part avec lui sans que le pre-push l'ait jugé, et la fusion par l'agent le refuse ensuite

> statut : fait · origine : J-2026-12-29-N · pour : socle · lu : backlog@84e8e086 · ref : ce commit

**Ce que je faisais** : un `git push origin <branche>` lançait le contrôle `pre-push`, plusieurs minutes parce que le commit A changeait du code. Pendant ce temps, j'ai fait un commit B sur la même branche, un fichier de mémoire.

**Attendu** : seul A part, ou B est jugé avant de partir.

**Ce qui s'est passé** : le `pre-push` a jugé A et l'a inscrit dans `pushed.json`, puis git, qui relit la branche au moment d'envoyer, a envoyé B. Il a affiché `X..A` ; GitHub a reçu `X..B`. **Le commit B est parti sans qu'aucun contrôle local l'ait jugé.** Le push suivant répond `Everything up-to-date`, et n'inscrit rien.

**Ce que ça coûte** : la fusion par l'agent est refusée, « le champ `sha` est, en entier, un des commits que ce clone a poussés en tête d'une branche », alors que B est la tête et que sa CI est verte. Il faut un commit de plus et une CI entière. Et un commit de code partirait de la même façon sans contrôle.

**Une piste** : à la fin du `pre-push`, comparer la branche locale au commit reçu sur l'entrée standard, et refuser si elle a bougé.

Vu avec le socle 0.7.0.

## Satisfait quand

- [x] l'humain a envoyé l'issue
