<!-- socle: couche=demandes zone=publique -->
# D-0118 — Changer cinq nombres attendus par un test de la pendule, pour que le moteur dépense son temps sur vingt-cinq coups au lieu de quinze quand il n'a pas d'incrément

> date : 2026-12-25

## Décision demandée

Autorises-tu à changer cinq nombres attendus par un seul test de la gestion du temps, pour que le nouveau réglage des parties sans incrément entre dans le moteur une fois ses deux derniers matchs passés ?

## Contexte

**Le projet.** ShallowRed est ton moteur d'échecs, écrit en Rust, dont le but est de jouer le plus fort possible à toutes les cadences classiques, la conduite de son temps comprise.

**Le chantier.** Depuis le 15 déc., où tu as demandé que le moteur joue bien à toutes les cadences, sa façon de dépenser sa pendule est mesurée. Le 25 déc. au matin, tu as autorisé un premier réglage : le moteur compte qu'il lui reste quinze coups à jouer, au lieu de douze, et dépense à chaque coup un quinzième de sa pendule. À douze secondes sans incrément, il y gagnait +21,68 Elo. Restait à voir si compter plus long rapporte encore.

**La question.** Oui : contre quinze coups, vingt rendent +6,70 ± 4,58 Elo et vingt-cinq +7,32 ± 4,67, à 12 secondes sans incrément, sur 5 600 parties chacun et sans une perte au temps. Un test du moteur vérifie au chiffre près le temps qu'il s'accorde dans ce cas ; il échoue donc, comme il le doit. La règle du projet te réserve le changement d'une valeur attendue.

Le réglage ne vaut que sans incrément et sans contrôle de temps annoncé. Avec un incrément, ou avec 40 coups en 15 minutes comme sur la liste CCRL, rien ne change.

Le test est `les_echeances_laissent_finir_une_iteration_entamee`, dans son cas « 24 secondes, sans incrément ». Il vérifie quatre limites douces, après lesquelles le moteur ne commence plus une nouvelle passe de réflexion, puis la limite dure, où il s'arrête net. En millisecondes, relevés en exécutant le test sur une copie :

| horizon retenu | les quatre douces | la dure |
|---|---|---|
| quinze coups, aujourd'hui | 2 920, 1 416, 820, 411 | 6 400 |
| **vingt-cinq coups, en tête** | 1 752, 849, 492, 246 | 3 840 |
| vingt coups, s'il bat vingt-cinq | 2 190, 1 062, 615, 308 | 4 800 |

Deux matchs restent avant l'entrée : vingt-cinq contre vingt, qui dit lequel des deux entre, puis un contrôle à une minute sans incrément, qui l'arrête s'il y perd.

## Éléments cités

- T-0162@83c67e12 — la tâche qui mesure un horizon plus long que quinze coups sans incrément.
- J-2026-12-25-AT@005cef05 — le verdict des deux matchs, job par job, et les deux matchs qui restent, leurs critères écrits avant de les lancer.

## Où regarder

- Le test d'aujourd'hui : [engine/src/search.rs, lignes 7300 à 7331](https://github.com/theodubus/chess/blob/82ef53a39657c2c70381b0ba582f9566aacf94a3/engine/src/search.rs#L7300-L7331). À vérifier, si tu veux : les cinq nombres de la ligne « quinze coups ».

## Options

- **Autoriser** : les cinq nombres changent dans le même commit que le réglage, une fois les deux matchs passés. Effort : quelques minutes de l'agent. Risque : une perte de quelques Elo à cadence longue sans incrément, que le contrôle ne verrait pas. Réversible : une valeur à remettre.
- **Refuser** : le moteur garde quinze coups et renonce à ~7 Elo dans les parties sans incrément. Aucun effort, aucun risque, réversible.

## Conséquences

- **Si tu valides** : le réglage entre dès que les deux matchs le permettent, à vingt-cinq ou à vingt coups selon le premier, sans te redemander ; s'ils le démentent, rien ne change.
- **Si tu refuses** : quinze coups restent, la mesure est gardée au journal et la tâche se ferme.
- **Sans réponse** : les deux matchs se jouent quand même, le réglage attend, et le reste de la file continue.

## Recommandation

Valider.

- **Vérifié** : les deux gains ci-dessus, zéro perte au temps sur 11 200 parties ; ce test est le seul du projet à tomber, à vingt comme à vingt-cinq coups.
- **Supposé** : le gain tient à une minute sans incrément et au-delà. C'est ce que le contrôle regarde.

## Réponses possibles

- `valider` — les cinq nombres prennent les valeurs du tableau, à vingt-cinq ou à vingt coups selon le match direct, dès que les deux matchs le permettent.
- `refuser` — quinze coups restent, la mesure s'archive.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
