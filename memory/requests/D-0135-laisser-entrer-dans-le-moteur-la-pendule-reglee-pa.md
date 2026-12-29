<!-- socle: couche=demandes zone=publique -->
# D-0135 — Laisser entrer dans le moteur la pendule réglée par sa campagne SPSA, et changer quatre tests qui figent ses valeurs

> date : 2026-12-29

## Décision demandée

Autoriser quatre tests à changer leurs valeurs attendues, nommés plus bas, pour que la pendule réglée, qui gagne 2,9 Elo, entre dans le moteur si son contrôle en partie longue ne montre pas une perte.

## Contexte

**Le projet.** ShallowRed est ton moteur d'échecs en Rust ; l'agent cherche le meilleur Elo possible, à toutes les cadences, et mesure chaque changement par un match.

**Le chantier.** Régler automatiquement la pendule, c'est-à-dire le temps que le moteur donne à chaque coup quand un incrément lui revient. Une campagne de 32 000 parties a réglé ensemble treize nombres, dont quatre signaux neufs : le retard sur l'adversaire à la pendule, le score qui ne bouge plus, la part de la recherche passée sur le meilleur coup, et le score qui baisse. Tu as validé de la même façon, le 27 décembre, les tests du grand réglage de la recherche.

**La question.** Ce réglage a gagné son match ce matin : **+2,93 Elo, à 1,79 près, sur 33 600 parties à 8 s + 0,08 s**. Son contrôle à 60 s + 0,6 s tourne, et finit vers 15 h 45. L'écrire dans le moteur fait tomber quatre tests qui recopient l'ancienne pendule, et une valeur attendue ne change qu'avec ton accord. Je te le demande maintenant pour ne pas attendre ensuite.

Le **budget** est le temps visé pour un coup. Le moteur n'entame plus de calcul après la limite **douce**, d'autant plus courte que son coup est stable, et s'interrompt à la limite **dure**.

**Trois tests recopient des durées**, en millisecondes, avant → après :
1. `le_budget_dhorloge_est_exact` : le budget d'une minute avec 0,1 s d'incrément, 4 100 → 4 050.
2. `les_echeances_laissent_finir_une_iteration_entamee` : avec une minute et 0,6 s d'incrément, le budget 4 600 → 4 550, les quatre douces 8 395, 4 071, 2 359, 1 182 → 8 321, 4 076, 2 270, 1 210, et la dure 18 400 → 18 473 ; avec 0,3 s à la pendule, les douces 150, 150, 128, 64 → 147, 147, 124, 66, et la dure 150 → 147.
3. `a_lapproche_dun_controle_la_dure_laisse_leur_part_aux_coups_suivants` : la dure avec 0,3 s à la pendule, 150 → 147.

**Un test perd une partie qui n'a plus d'objet** :
4. `sans_increment_la_pendule_suit_son_propre_horizon` : ses trois premières lignes appellent une petite fonction, `open_horizon`, qui choisissait entre la pendule avec et sans incrément. Les deux sont maintenant séparées, donc cette fonction disparaît, et ces lignes avec elle. Le test vérifie toujours que chaque pendule suit sa règle, et le vérifie aussi pour un incrément d'une milliseconde.

Aucun de ces tests ne porte sur une règle du jeu, et aucun ne disparaît. Quinze s'ajoutent, sur les signaux neufs. La mort subite et les parties avec contrôle annoncé gardent leur pendule, à la milliseconde près.

## Éléments cités

- J-2026-12-29-J@8dfd5fe0 — le verdict du match, ses vingt-quatre lots, et le contrôle long écrit avant de partir
- J-2026-12-28-P@1ce3cd47 — la campagne relevée, les treize nombres, départ et arrivée
- T-0190@ea348147 — la tâche ouverte qui porte la campagne, et qui fera entrer le réglage

## Où regarder

- [La rustine prête](https://github.com/theodubus/chess/blob/541d0df75b893a5a36f8ac0592f253be151e3a86/tools/attic/t0190-entree-de-la-pendule.patch) : vérifier que les quatre tests nommés ne changent que comme listé plus haut.
- [Le journal du jour](https://github.com/theodubus/chess/blob/541d0df75b893a5a36f8ac0592f253be151e3a86/memory/journal/2026-12-31.md), entrée J-2026-12-29-J : le tableau des vingt-quatre lots.

## Options

- **`valider`** : si le contrôle long ne montre pas une perte, la pendule entre en un commit avec ces valeurs. Effort nul pour toi. Risque faible : c'est celle du candidat qui a gagné. Réversible en annulant un commit.
- **`refuser`** : la pendule reste celle d'aujourd'hui, et ce gain dehors. Effort nul, réversible par une demande neuve.

## Conséquences

Si tu valides, elle entre dès le contrôle lu, sauf perte démontrée. Si tu refuses, rien ne change dans le moteur, et le verdict s'inscrit au journal. Sans réponse, le contrôle finit quand même, puis l'entrée attend ; les autres matchs continuent.

## Recommandation

`valider`. **Vérifié** : le gain, sur l'ensemble des vingt-quatre lots ; la pendule écrite rend les mêmes durées que celle du candidat mesuré sur six millions de pendules tirées au hasard, et le même arbre de recherche. **Supposé** : que le gain tienne en partie longue. J'en attends +2, de −4 à +8, et le contrôle, précis à 5 Elo près, n'arrêtera qu'une vraie perte.

## Réponses possibles

- `valider` — les tests nommés changent de valeur, et la pendule entre, sauf si son contrôle à 60 s + 0,6 s montre une perte
- `refuser` — la pendule n'entre pas, et le verdict s'inscrit comme une borne
- `contexte-insuffisant` — la demande me revient, et je la réécris en une demande qui la remplace
