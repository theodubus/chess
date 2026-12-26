<!-- socle: couche=demandes zone=publique -->
# D-0122 — Changer deux tests de la pendule, pour que deux réglages gagnants entrent dans le moteur

> date : 2026-12-26

## Décision demandée

Autorises-tu à changer six nombres attendus par deux tests de la gestion du temps, pour que deux réglages qui ont gagné leur match entrent dans le moteur ?

## Contexte

**Le projet.** ShallowRed est ton moteur d'échecs, écrit en Rust, dont le but est de jouer le plus fort possible à toutes les cadences classiques, la conduite de son temps comprise.

**Le chantier.** Depuis le 15 déc., où tu as demandé que le moteur joue bien à toutes les cadences, sa façon de dépenser sa pendule est mesurée, cas par cas. Le 25 déc., tu as autorisé deux réglages, entrés depuis, et retenu la suggestion d'en mesurer un troisième, pour les cadences de tournoi. Restaient deux matchs, finis cette nuit, sans une seule perte au temps.

**La question.** Les deux sont gagnés. Deux tests du moteur vérifient au chiffre près le temps qu'il s'accorde : ils échouent dès que le réglage change, comme ils le doivent, et la règle du projet te réserve le changement d'une valeur attendue.

**Premier réglage : sans incrément, compter vingt coups à venir au lieu de vingt-cinq.** Quand aucune seconde ne s'ajoute à chaque coup, le moteur partage sa pendule entre les coups qu'il suppose lui rester. En direct, vingt battent vingt-cinq de +4,28 ± 4,37 Elo, à 12 secondes par partie, sur 5 600 parties ; un premier match direct disait déjà +4,34 ± 4,41. Le 25 déc., tu avais validé ces cinq nombres « à vingt-cinq ou à vingt coups » ; vingt-cinq est entré le premier, et le contrôle automatique tient ta réponse pour utilisée. Je te la redemande donc au lieu de le contourner.

**Second réglage : en cadence de tournoi, compter l'incrément entier.** Il ne joue que si l'interface annonce un contrôle de temps ET un incrément, comme 40 coups en 90 minutes plus 30 secondes par coup. Le moteur ne compte aujourd'hui que la moitié de l'incrément dans le budget d'un coup, et peut y consacrer trois budgets au plus. Le réglage en compte la totalité, et va jusqu'à quatre. Il gagne +3,27 ± 2,52 Elo à 40 coups en 8 secondes plus 0,04, sur 16 800 parties. Un contrôle à une cadence plus longue part dans la file ; il l'arrête s'il y perd.

Avec 40 coups en 15 minutes sans incrément, la cadence de la liste CCRL, rien ne change dans les deux cas.

Les nombres, en millisecondes, relevés en exécutant les tests avec chaque réglage :

| test | situation | attendu aujourd'hui | attendu ensuite |
|---|---|---|---|
| `les_echeances_laissent_finir_une_iteration_entamee` | 24 s, sans incrément : les quatre limites après lesquelles il ne commence plus une passe de réflexion | 1 752, 849, 492, 246 | 2 190, 1 062, 615, 308 |
| le même | la limite où il s'arrête net | 3 840 | 4 800 |
| `le_budget_dhorloge_est_exact` | 60 s, trente coups annoncés, incrément 0,1 s : budget d'un coup | 2 050 | 2 100 |

## Éléments cités

- T-0176@8d4acb9f — la tâche du match direct entre vingt et vingt-cinq coups, qui attend cette réponse.
- T-0174@e78c97d1 — la tâche du réglage des cadences de tournoi, dont le contrôle est dans la file.
- D-0118@557af59c — ta validation du 25 déc., qui donnait déjà les cinq premiers nombres.

## Où regarder

- Les cinq premiers nombres : [engine/src/search.rs, lignes 7403 à 7413](https://github.com/theodubus/chess/blob/d1b675bee5a7d045e7c125d07a0033d0058dfcb2/engine/src/search.rs#L7403-L7413). À vérifier, si tu veux : `soft` et `hard` du cas « 24 000 ».
- Le sixième : [engine/src/search.rs, lignes 7224 à 7240](https://github.com/theodubus/chess/blob/d1b675bee5a7d045e7c125d07a0033d0058dfcb2/engine/src/search.rs#L7224-L7240). À vérifier : 2 050, soit 60 000 / 30 plus la moitié de 100.

## Options

- **Autoriser** : les cinq premiers nombres changent tout de suite avec leur réglage, le sixième avec le sien, une fois son contrôle passé. Effort : quelques minutes de l'agent. Risque : une perte de quelques Elo à cadence longue, qu'un contrôle de 2 400 parties ne verrait pas. Réversible : trois valeurs à remettre.
- **Refuser** : le moteur garde sa pendule d'aujourd'hui, et renonce à ~4 Elo sans incrément et à ~3 en cadence de tournoi. Aucun effort, aucun risque, réversible.

## Conséquences

- **Si tu valides** : le premier réglage entre aussitôt ; le second dès que son contrôle le permet, sans te redemander ; si le contrôle le dément, il n'entre pas.
- **Si tu refuses** : les deux restent aux archives avec leur mesure, et leurs tâches se ferment.
- **Sans réponse** : le contrôle se joue quand même, les deux réglages attendent, et le reste de la file continue.

## Recommandation

Valider.

- **Vérifié** : les deux points au-dessus de zéro, et zéro perte au temps sur 22 400 parties ; chaque réglage ne fait tomber que le test de sa ligne, avec ces nombres.
- **Supposé** : le gain de vingt coups est réel. Pris seul, son match ne le démontre pas, zéro restant tout juste dans l'intervalle ; deux matchs indépendants disent pourtant la même chose. Et les deux gains tiennent aux cadences longues.

## Réponses possibles

- `valider` — les six nombres prennent les valeurs du tableau, le dernier seulement si le contrôle à cadence plus longue ne dément pas son réglage.
- `refuser` — les deux tests et la pendule restent tels quels, les mesures s'archivent.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
