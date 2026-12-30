<!-- socle: couche=demandes zone=publique -->
# D-0136 — Laisser entrer dans le moteur trois réglages de recherche gagnants, et adapter deux tests qu'ils font tomber

> date : 2026-12-30

## Décision demandée

Autoriser deux tests du moteur à être adaptés, comme décrit plus bas, pour que trois réglages de recherche qui ont chacun gagné leur match entrent ensemble, si leur match commun gagne aussi.

## Contexte

**Le projet.** ShallowRed est ton moteur d'échecs en Rust ; l'agent cherche le meilleur Elo possible, à toutes les cadences, et mesure chaque changement par un match.

**Le chantier.** Une file de matchs essaie une cinquantaine d'idées sur la recherche, la partie du moteur qui explore les coups. Trois ont gagné, chacune seule, à 8 s + 0,08 s :
- **chercher plus loin un coup vraiment seul à tenir**, deux ou trois demi-coups de plus au lieu d'un : +6,56 Elo, à 2,56 près, et +2,37 à 5,24 près à 60 s + 0,6 s ;
- **retenir les bons coups selon ce que l'adversaire attaque** : quitter une case attaquée et s'y poser ne se notent plus ensemble : +5,13 Elo, à 2,50 près. Son contrôle à 60 s + 0,6 s finit ce soir vers 22 h 50 ;
- **retenir les bons coups selon la structure de pions** : +4,45 Elo, à 2,56 près.

**La question.** Des gains ne s'additionnent pas toujours : les trois jouent donc un match ensemble, qui part ce soir ou cette nuit. S'il gagne, les écrire dans le moteur fait tomber deux tests, et un test ne change qu'avec ton accord. Je te le demande maintenant pour ne pas attendre ensuite.

**Les deux tests**, avant → après :
1. `une_coupure_triviale_retient_le_killer_et_laisse_les_historiques` vérifie qu'un coup qui a coupé la recherche gagne une bonne note. La note est désormais rangée ailleurs, selon les cases attaquées. Le test la lit à sa place neuve ; ce qu'il exige, une note au-dessus de zéro, ne change pas.
2. `la_pendule_lit_les_signaux_de_la_derniere_iteration` vérifie, sur quatre positions, que la pendule lit bien ce que la recherche vient de faire, et que deux de ses compteurs diffèrent à chaque fois, sans quoi les confondre passerait inaperçu. La recherche ayant changé, ils valent deux tous les deux sur la quatrième. Elle y cherche donc à la profondeur 10 au lieu de 9, où ils diffèrent de nouveau ; ce que le test exige ne change pas.

Aucun ne porte sur une règle du jeu, aucun ne disparaît, et cinq s'ajoutent. Le nombre de nœuds de référence change aussi, ce que tu as déjà autorisé le 21 décembre pour tout changement de recherche.

## Éléments cités

- T-0215@ea41768c — la tâche ouverte qui réunit les trois réglages, les mesure ensemble et les fera entrer
- J-2026-12-30-V@5149bd7d — la version commune : ce qu'elle change, son coût, son match et le critère écrits avant de partir
- J-2026-12-30-T@e0a7abd7 — les verdicts du premier réglage en partie longue et de la structure de pions
- J-2026-12-30-L@3873c789 — le verdict du réglage des cases attaquées
- D-0095@cbd993f7 — ton accord du 21 décembre pour recopier le nombre de nœuds à chaque changement de recherche

## Où regarder

- [La rustine prête](https://github.com/theodubus/chess/blob/0763869d1619645de194251073c0677f9a39c4ec/tools/attic/t0215-entree-du-groupe.patch) : vérifier que, parmi les tests qui existaient, seuls les deux nommés changent, le nombre de nœuds et des appels à une fonction renommée mis à part.

## Options

- **`valider`** : si le match commun gagne et que son contrôle en partie longue ne montre pas une perte, les trois réglages entrent avec ces deux tests adaptés. Effort nul pour toi. Risque faible : ce que chaque test exige ne change pas. Réversible en annulant un commit.
- **`refuser`** : les réglages restent dehors, avec leur gain. Effort nul, réversible par une demande neuve.

## Conséquences

Si tu valides, ils entrent dès les deux matchs lus. Si tu refuses, le moteur reste tel quel et les verdicts s'inscrivent au journal. Sans réponse, les matchs finissent quand même, puis l'entrée attend ; le reste avance.

## Recommandation

`valider`. **Vérifié** : chaque réglage, pris seul dans cette version, explore exactement le même arbre que dans le match qu'il a gagné, et un relecteur l'a refait de son côté ; les 435 tests du moteur passent avec les deux adaptés, et ces deux-là seulement tombent sinon. **Supposé** : le gain des trois ensemble. J'en attends +11 Elo, de +6 à +16 ; leur somme ferait +16.

## Réponses possibles

- `valider` — les deux tests nommés sont adaptés comme décrit, et les trois réglages entrent si leur match commun gagne et que son contrôle à 60 s + 0,6 s ne montre pas une perte
- `refuser` — les trois réglages n'entrent pas, et leurs verdicts s'inscrivent comme des bornes
- `contexte-insuffisant` — la demande me revient, et je la réécris en une demande qui la remplace
