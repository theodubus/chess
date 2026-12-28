<!-- socle: couche=backlog zone=publique -->
# B-0166 — Le seuil de la semaine qui retient une session programmée se règle avec Théo, une fois finis les quotas doublés, après le 4 janvier 2027

> statut : bloqué · origine : J-2026-12-26-AU · lu : backlog@be59721f · réserve : un réglage de Théo, daté d'après le 4 janvier 2027, sans lot de l'agent d'ici là · trié : L-0092

**Attend** : la fin des quotas doublés par Anthropic, le 4 janvier 2027 (C-0025@31febc47). Théo, le 26 déc. : « La c'est compliqué pour moi de dire si 75% c'est un bon seuil, le quota x2 jusqu'à début
janvier me biaise, je verrais a ce moment là ».

Une session programmée recule son départ à la remise à zéro de la semaine quand l'utilisation, coût estimé du lot compris, passe 75 %, le défaut du socle ; à 100, la semaine ne borne pas. Le réglage est
`[handoff] week_ceiling`, dans la politique, que Théo seul écrit. D'ici là, 75 % tient, et Théo y déroge à la main, session par session (D-0128).

**Le 28 déc., Théo passe à 85 %** sans attendre (D-0131, J-2026-12-28-G). Il l'écrit lui-même dans la politique ; la question ci-dessous se repose alors à partir de 85.

**De quoi juger**, sous quotas doublés, du 25 au 26 déc. : un lot prend 1 à 3 points de la semaine, une longue session 4 à 6 (J-2026-12-26-AU). Une fois les quotas revenus, le même travail en prendrait
environ le double, ce qui reste à mesurer.

## Satisfait quand

- [ ] la question est reposée à Théo après le 4 janvier 2027, avec ce qu'une session coûte alors, et sa réponse est consignée : 75 % gardé, ou un autre seuil écrit par lui dans la politique
