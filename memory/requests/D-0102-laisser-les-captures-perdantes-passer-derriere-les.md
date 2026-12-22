<!-- socle: couche=demandes zone=publique -->
# D-0102 — Laisser les captures perdantes passer derrière les killers, en récrivant le test qui l'interdit

> date : 2026-12-22

## Décision demandée

Autoriser le changement qui range les captures perdantes derrière les coups « killers » à récrire le test `les_etages_rendent_leurs_coups_dans_lordre`, qui affirme l'ordre d'aujourd'hui.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust, qui parle UCI ; l'agent cherche le meilleur Elo possible et mesure chaque changement par un match avant de le garder dans `main`.

**Le chantier.** Mesurer des techniques de recherche jamais essayées, ou écartées sur un moteur qui a beaucoup changé depuis. Un écran, le rejeu de soixante parties qui compte les positions cherchées sans dire la force, en a retenu plusieurs aujourd'hui. Le premier match, trois changements de la mémoire des coups, n'attend pas cette demande.

**La question.** L'une des techniques retenues change l'ordre dans lequel la recherche essaie les coups d'une position. Aujourd'hui, toutes les captures passent d'abord, même celles qui perdent du matériel à l'échange ; puis les killers, des coups calmes qui viennent de réfuter une position voisine ; puis les autres coups calmes. La technique essaie les captures perdantes après les killers. Un test affirme l'ordre actuel, et un test ne se récrit pas sans ton accord.

Le détail : 54 % des captures sont perdantes à l'échange. Ajoutée aux trois autres changements, la technique rétrécit encore l'arbre de recherche de 2,5 %, et le premier coup essayé suffit dans 85 % des coupures (les positions où un coup trop bon arrête la recherche) au lieu de 80 %. J'en attends 0 à +5 Elo, confiance faible.

Le test récrit exigerait, dans l'ordre : le coup que la mémoire de la recherche propose, les captures qui ne perdent pas, les killers, les captures perdantes, puis les coups calmes. Il garderait ce qu'il protège vraiment : quand la recherche abandonne les coups calmes restants, elle ne saute jamais une capture.

## Éléments cités

- T-0111@e21f5919 — la tâche qui écrit ce changement et le mesure, une fois ta réponse donnée.
- J-2026-12-22-AS@ec997888 — la mesure de l'écran du 22 décembre au soir, avec la part de chaque technique.

## Où regarder

- [engine/src/search.rs](https://github.com/theodubus/chess/blob/c6c6fe902b659b5c281b37354ea8f65d38133437/engine/src/search.rs) : le test `les_etages_rendent_leurs_coups_dans_lordre`, dont le commentaire de tête dit l'ordre d'aujourd'hui et pourquoi il compte.

## Options

- **`valider`** : le test est récrit dans le commit du candidat, annulé aussitôt le temps de son match, et gardé seulement s'il gagne. Effort nul pour toi ; risque faible, le match tranchant ; réversible en annulant ce commit.
- **`refuser`** : l'ordre actuel reste, et la technique n'est pas mesurée. Effort nul ; risque : laisser passer quelques Elo ; réversible par une demande neuve.

## Conséquences

Si tu valides, l'agent écrit le candidat après le verdict du premier match, sans autre question. Si tu refuses, la technique reste au rang des idées écartées, avec sa mesure. Sans réponse, elle attend, et les autres candidats passent devant.

## Recommandation

`valider`. Vérifié : la part d'arbre retirée et celle des premiers coups qui suffisent, sur 6 951 positions de soixante parties. Supposé : le gain en Elo, jamais mesuré ; et qu'aucun autre test ne tombe, ce que l'agent vérifiera en écrivant le candidat. Un autre test touché ferait l'objet d'une autre demande.

## Réponses possibles

- `valider` — ce test peut être récrit pour le nouvel ordre, dans le candidat, et gardé s'il gagne.
- `refuser` — l'ordre actuel reste, et la technique n'est pas mesurée.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
