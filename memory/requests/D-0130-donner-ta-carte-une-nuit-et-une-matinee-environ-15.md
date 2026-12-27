<!-- socle: couche=demandes zone=publique -->
# D-0130 — Donner ta carte une nuit et une matinée, environ 15 h 30, au réseau large à couches

> date : 2026-12-27

## Décision demandée

Donner ta carte environ 15 h 30, en une fois, à un réseau qui réunit les deux formes gagnantes : plus large, et avec des couches.

## Contexte

**Le projet.** ShallowRed est ton moteur d'échecs en Rust. Il juge une position par un petit réseau de neurones, embarqué dans le binaire et entraîné sur ta carte graphique, la seule qui le puisse.

**Le chantier.** Trouver la forme du prochain réseau par des essais courts, avant un entraînement long. Tu as donné trois nuits pour cela depuis le 25 décembre, et les trois réseaux sont finis. En parallèle, j'ai accéléré deux formes que le moteur ne savait pas jouer assez vite : les couches et les menaces.

**La question.** Deux verdicts sont tombés ce soir, et ils désignent la même direction. Ta carte est libre.

- **Le large** : 768 neurones au lieu de 512. Il bat sa base de 9,1 Elo, à 2,7 près. C'est net.
- **Les couches** : deux petites couches de calcul de plus avant la note finale. Elles tiennent leur temps, +2 Elo en partie courte et +3,4 en partie longue, ce qui reste dans l'incertitude. Mais plus d'un tiers des sorties de la première couche de ce réseau étaient mortes, à zéro partout. J'ai corrigé cela dans le programme d'entraînement ce matin.

Un superlot, c'est 100 millions de positions montrées au réseau. Celui qui joue en a vu 800 ; tes trois réseaux courts, 400.

| forme | vitesse du moteur | gain attendu sur le réseau qui joue | carte |
|---|---|---|---|
| **large et couches, 400 superlots** | × 0,76 | **+6, de −5 à +16** | ~15 h 30 |
| large seul, 800 superlots | × 0,91 | +9, de +2 à +16 | ~27 h |
| menaces et couches, 384 neurones | × 0,64 | 0, de −30 à +30 | pas mesurée |

Les menaces disent au réseau quelle pièce attaque laquelle. C'est la forme des moteurs les plus forts, mais elle ralentit beaucoup le nôtre, et rien ne dit encore ce qu'elle rapporte chez nous. Elle vient après, sur un réseau qui a déjà des couches.

**Pourquoi ne pas prendre le gain le plus sûr**, le large seul à 800 : il vaut 27 h et n'apprend rien. Les six moteurs forts que j'ai lus ont tous des couches, et elles leur rapportent surtout en partie longue. L'entraînement long, à la fin, doit savoir s'il en porte.

## Éléments cités

- J-2026-12-27-AH@14a602c4 — l'entrée du journal qui porte le plan, les attendus et la vitesse mesurée de chaque forme
- B-0169@fb89cf5a — le besoin ouvert pour ce réseau, avec la suite écrite d'avance

## Où regarder

- [Le journal du jour](https://github.com/theodubus/chess/blob/d20f54eadfcd909fce2d08f8405b91086f2ea248/memory/journal/2026-12-29.md), entrée J-2026-12-27-AH : le tableau des formes, et ce que chaque résultat déciderait.

## Options

- **Le large à couches, 400 superlots, ce que je conseille.** ~15 h 30. Effort pour toi : une commande, le portable sur secteur et capot ouvert ; tu peux figer par `Ctrl+Z` et reprendre par `fg`, comme aujourd'hui. Risque : les couches ne rapportent rien sur un réseau large, et on le sait pour 15 h au lieu de 31. Réversible : rien n'entre dans le moteur sans match gagné.
- **Le même à 800 superlots.** ~31 h. Il vaudrait environ 5 Elo de plus, mais il mélange deux changements, et la forme peut encore bouger avec les menaces. Même effort, réversible.
- **Le large seul, 800 superlots.** ~27 h. Le gain le plus sûr, sans rien apprendre des couches. Même effort, réversible.

## Conséquences

- **Si tu valides** : le script est prêt et éprouvé sans carte ; je te donne la commande dès que la pull request 497 est fusionnée, et tu la lances quand tu veux.
- **Si tu refuses** : le réseau actuel reste, et je reviens quand un fait neuf le justifie.
- **Sans réponse** : rien n'est bloqué, les matchs de recherche continuent.

## Recommandation

Valider.

**Vérifié** : le gain du large, sur 16 800 parties ; la tenue des couches, sur 16 800 parties courtes et 2 640 longues ; la vitesse du moteur sous chaque forme, sur cette machine.

**Supposé** : que les deux gains s'ajoutent, et que des sorties toutes vivantes rapportent plus. Confiance faible. La durée est prolongée de tes réseaux précédents, et rien ne dit encore que ce réseau tient dans les 4 Go de ta carte : l'essai de quinze minutes le dira avant la nuit.

## Réponses possibles

- `valider` — je te donne la commande du large à couches, à 400 superlots
- `couches-800` — le même réseau, à 800 superlots
- `large-800` — le large seul, à 800 superlots
- `refuser` — aucun entraînement pour l'instant
- `contexte-insuffisant` — la demande me revient, et je la réécris en une demande qui la remplace
