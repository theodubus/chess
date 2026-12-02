<!-- socle: couche=backlog zone=publique -->
# T-0032 — Relever la campagne SPSA et lancer le match de son θ final contre main, l'attendu, le critère et la puissance écrits avant

> statut : fait · origine : J-2026-12-02-Y · besoin : B-0017 · après : T-0028 · ref : J-2026-12-02-Z, J-2026-12-02-AA, ADR-0043, ce commit · lu : backlog@0d80dbe8 · utilisation-début : 1 %, 61 %

La campagne lancée par T-0028 (J-2026-12-02-M), huit manches de dix
jobs à `8+0,08`, finie : son `θ` final relevé sur l'artefact
`spsa-etat` de la dernière manche, chaque paramètre contre ses bornes,
son coût en parties et en heures de runner ; puis le `θ` arrondi devient
un candidat, mesuré par `match.yml` contre `main` à `8+0,08`, à longueur
fixe, selon la règle de fin écrite avant (J-2026-12-02-I) et le skill
`lancer-un-match`. Le commit révoqué que prévoyait B-0017 ne passait pas
`tools/verify.sh` (J-2026-12-02-Z) : le candidat est le commit de `main`
compilé avec les réglages du `θ`, par l'entrée `reglages_candidat` que
cette tâche ajoute à `match.yml` (ADR-0043). Le verdict, et la
règle de reprise à chaque réseau que B-0017 demande, viennent au relevé
du match, une tâche suivante.

## Fait quand

- [x] le `θ` final, les paramètres contre leurs bornes et le coût de la campagne sont au journal
- [x] `match.yml` compile le seul candidat avec les réglages qu'on lui donne, refuse un réglage mal formé, inconnu du commit ou sans effet, et le dit au nom du run et au résumé ; éprouvé en local sur le `θ` et sur chaque refus
- [x] l'attendu, le critère et la puissance du match sont au journal avant le premier job, puis ses runs, sa graine et sa fin attendue
