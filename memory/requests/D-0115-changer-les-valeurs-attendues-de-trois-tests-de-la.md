<!-- socle: couche=demandes zone=publique -->
# D-0115 — Changer les valeurs attendues de trois tests de la pendule pour y faire entrer le réglage qui a gagné +5,23 Elo

> date : 2026-12-25

## Décision demandée

Autorises-tu à changer les nombres attendus par trois tests de la gestion du temps, pour que le nouveau réglage de la pendule entre dans le moteur une fois son contrôle passé ?

## Contexte

**Le projet.** ShallowRed est ton moteur d'échecs, écrit en Rust, dont le but est de jouer le plus fort possible à toutes les cadences classiques, la conduite de son temps comprise.

**Le chantier.** Depuis le 15 déc., où tu as demandé que le moteur joue bien à toutes les cadences, sa façon de dépenser sa pendule est mesurée. Le 24 déc., une simulation sur des parties enregistrées a désigné un réglage meilleur. Dans la nuit du 24 au 25, il a gagné son match : +5,23 ± 2,50 Elo à 8 secondes plus 0,08 par coup, sur 16 800 parties, sans une seule perte au temps. Il reste un contrôle, déjà dans la file : une cadence plus longue, et une cadence sans incrément.

**La question.** Trois tests du moteur vérifient au chiffre près combien de temps il s'accorde pour un coup. Le nouveau réglage change ces chiffres : les tests échouent, comme ils le doivent. La règle du projet réserve à toi seul le changement d'une valeur attendue.

Ce que fait le réglage, quand l'interface n'annonce pas de contrôle de temps. Le moteur calcule un budget par coup, puis deux limites : la douce, après laquelle il ne commence plus une nouvelle passe de réflexion, et la dure, où il s'arrête net.

| | aujourd'hui | nouveau |
|---|---|---|
| budget d'un coup | un douzième de la pendule, plus la moitié de l'incrément | un quinzième de la pendule, plus l'incrément entier |
| limite dure | trois budgets | quatre budgets, et jamais plus de la moitié de la pendule |

Avec un contrôle annoncé, comme les 40 coups en 15 minutes de la liste CCRL, rien ne change.

Les nombres, en millisecondes, vérifiés en exécutant les tests sur une copie :

| test | situation | attendu aujourd'hui | attendu ensuite |
|---|---|---|---|
| `le_budget_dhorloge_est_exact` | 60 s, incrément 0,1 s : budget | 5 050 | 4 100 |
| `les_echeances_laissent_finir_une_iteration_entamee` | 60 s, incrément 0,6 s : budget | 5 300 | 4 600 |
| le même | les quatre douces, puis la dure | 9 672, 4 690, 2 718, 1 362, puis 15 900 | 8 395, 4 071, 2 359, 1 182, puis 18 400 |
| le même | 24 s sans incrément | 3 650, 1 770, 1 026, 514, puis 6 000 | 2 920, 1 416, 820, 411, puis 6 400 |
| le même | 0,3 s, incrément 1 s | 250, 221, 128, 64, puis 250 | 150, 150, 128, 64, puis 150 |
| `a_lapproche_dun_controle_la_dure_laisse_leur_part_aux_coups_suivants` | 0,3 s, incrément 1 s, sans contrôle annoncé : la dure | 250 | 150 |

Si le contrôle sans incrément dément le réglage, il ne vaudra que lorsqu'il y a un incrément, et la ligne « 24 s sans incrément » gardera ses nombres d'aujourd'hui.

## Éléments cités

- T-0149@5cfa8e65 — la tâche qui a choisi le réglage par simulation, puis l'a mesuré en match.
- T-0158@28cb1948 — la tâche du contrôle, puis de l'entrée du réglage dans le moteur.
- J-2026-12-25-A@32850327 — le verdict du match, job par job.
- J-2026-12-25-B@0ac4e201 — les deux contrôles, leurs critères écrits avant de les lancer.

## Où regarder

- Le verdict du match : [J-2026-12-25-A](https://github.com/theodubus/chess/blob/524ca9e444f23fc89e495770ede47e5f7d5d5fd6/memory/journal/2026-12-23.md#j-2026-12-25-a--t-0149--lincr%C3%A9ment-entier-entre-au-budget-de-la-pendule-523--250-elo-%C3%A0-8008-au-premier-regard--reste-le-contr%C3%B4le-%C3%A0-cadence-plus-longue-et-sans-incr%C3%A9ment). À vérifier : le tableau des douze jobs et la ligne « +5,23 ± 2,50 ».
- Les tests d'aujourd'hui : [engine/src/search.rs, lignes 7040 à 7315](https://github.com/theodubus/chess/blob/524ca9e444f23fc89e495770ede47e5f7d5d5fd6/engine/src/search.rs#L7040-L7315). À vérifier, si tu veux : les nombres de la colonne « aujourd'hui ».

## Options

- **Autoriser** : les nombres du tableau changent dans le même commit que le réglage, une fois le contrôle passé. Effort : quelques minutes de l'agent. Risque : le contrôle ne verrait pas une perte de quelques Elo à cadence longue. Réversible : quatre valeurs à remettre.
- **Refuser** : le moteur garde sa pendule d'aujourd'hui et renonce aux +5 Elo. Aucun effort, aucun risque, réversible.

## Conséquences

- **Si tu valides** : le réglage entre dès que le contrôle le permet, sans te redemander ; si le contrôle le dément, rien ne change.
- **Si tu refuses** : le réglage reste dans les archives du projet avec sa mesure, et la tâche se ferme.
- **Sans réponse** : le contrôle se joue quand même, le réglage attend, et le reste de la file continue.

## Recommandation

Valider.

- **Vérifié** : +5,23 ± 2,50 Elo à 8+0,08, zéro perte au temps sur 16 800 parties ; les trois tests passent avec les nombres du tableau, et aucun autre test du projet ne tombe.
- **Supposé** : le gain tient à cadence longue et le réglage ne coûte rien sans incrément. C'est ce que le contrôle regarde.

## Réponses possibles

- `valider` — les nombres du tableau changent avec le réglage, dès que le contrôle le permet.
- `refuser` — la pendule d'aujourd'hui reste, le réglage s'archive avec sa mesure.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
