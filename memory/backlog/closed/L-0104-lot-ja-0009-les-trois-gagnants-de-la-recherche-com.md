<!-- socle: couche=backlog zone=publique -->
# L-0104 — Lot JA-0009 : les trois gagnants de la recherche composés, mesurés ensemble, puis entrés

> statut : fait · origine : J-2026-12-30-T · après : T-0215 · lu : backlog@b6ae205b · utilisation-début : 21 % @ 2026-12-30T21:40:00Z, 67 % @ 2027-01-03T20:00:00Z · ref : J-2026-12-31-U · utilisation-fin : 15 % @ 2026-12-31T20:40:00Z, 82 % @ 2027-01-03T20:00:00Z

Une seule tâche, qui touche `engine/src/search.rs` et `engine/src/memory.rs` : les trois formes adoptées contre la même base entrent ensemble ou pas, et se relisent ensemble. Les verdicts qui les ont fait naître restent à L-0097.

## Revues

### Passe 1 — 2026-12-30

Commits : 37bee69f..df5b80f6
- Ouvre : rien

### Passe 2 — 2026-12-31

Commits : 894a2655 + l'entrée des trois formes dans `main`

- Relue par l'agent lui-même : la rustine relue à la passe 1, appliquée telle quelle, et ses deux points, moins de 40 lignes : aucun bloquant. L'arbre est celui du commit mesuré à la profondeur 12, au nœud près.
- Ouvre : rien

### Passe 3 — 2026-12-31

Commits : 5b224ce0..6934b558

- Bloquant : l'appel de `verified_extension` portait une soustraction neuve, dont le mutant survivait ; la fonction reçoit les deux scores
- Bloquant : J-2026-12-31-U commitée avec un mot de remplissage à la place du crible, et un titre qui comptait cinq trous pour quatre
- Ouvre : rien
