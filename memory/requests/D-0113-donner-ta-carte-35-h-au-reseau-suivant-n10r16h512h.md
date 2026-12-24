<!-- socle: couche=demandes zone=publique -->
# D-0113 — Donner ta carte ~35 h au réseau suivant, n10r16h512h : celui qui joue désormais, entraîné deux fois plus longtemps, 1 600 superlots

> date : 2026-12-24

## Décision demandée

Donner ta carte environ 35 h, coupables en plusieurs fois, pour entraîner n10r16h512h : le réseau qui joue désormais, refait à l'identique avec deux fois plus de superlots.

## Contexte

**Le projet.** ShallowRed est ton moteur d'échecs en Rust. Il juge une position par un petit réseau de neurones, embarqué dans le binaire et entraîné sur ta carte graphique, la seule qui le puisse.

**Le chantier.** Rendre ce réseau plus fort. Le 22 décembre, tu as accepté d'entraîner deux réseaux sur des données neuves. Le premier n'a rien démontré. Le second, n10r16h512g, vient de gagner son match et devient le réseau du moteur : +3,10 ± 2,75 Elo sur 16 800 parties. Le 24 décembre, tu as demandé que je te propose un réseau dès qu'il vaut d'être entraîné.

**La question.** Ta carte est libre et le verdict vient de tomber. Le levier qui me paraît le meilleur est la durée de l'entraînement, jamais essayée au-delà de 800 superlots.

Un superlot, c'est 100 millions de positions montrées au réseau. Le nôtre en voit 800, soit 80 milliards. Comme les données ont beaucoup grossi, chaque position n'est plus vue que 5 fois. La dernière fois que doubler la durée a payé (+5,43 ± 3,34 Elo, le 21 octobre), on passait de 13 à 26 fois. À 5 fois, le réseau n'a sans doute pas fini d'apprendre de ce qu'il a.

Rien d'autre ne change : mêmes données, déjà sur ton portable, même architecture, même vitesse de jeu. Le match dira donc ce que vaut la durée seule.

## Éléments cités

- B-0028@947fdc84 — le besoin d'entraîner 1 600 superlots, gardé pour la fin parce que le bon réglage dépend des données et de l'architecture ; tout ce qu'il attendait est clos
- J-2026-12-24-AX@cec46cbe — l'entrée du journal qui rend le verdict de n10r16h512g et compare les réseaux possibles ensuite
- J-2026-12-24-AV@7a6add78 — la mesure de ce que coûterait un réseau plus large : 12,7 % de temps en plus à 768 unités

## Où regarder

- [Le journal du jour](https://github.com/theodubus/chess/blob/claude/vibrant-tesla-zh0p23/memory/journal/2026-12-23.md), entrée J-2026-12-24-AX : le tableau du match, puis « Le prochain réseau », où chaque piste écartée a sa raison.

## Options

- **1 600 superlots, ce que je conseille.** Environ 34 h 50 de carte, deux fois les 17 h 23 du dernier. Gain estimé : +2 à +10 Elo, le plus probable vers +5, confiance faible. Effort pour toi : une commande, le portable sur secteur et capot ouvert, une vingtaine de Go libres. Risque : qu'il ne gagne rien, et les heures de carte sont perdues. Réversible : le réseau n'entre que s'il gagne son match.
- **Deux réseaux de 17 h 23 à la place** : l'un avec un autre nombre de sorties, l'autre avec une part de données de Leela Chess Zero. Même durée de carte, même effort, deux questions jamais mesurées. Risque plus grand : aucune mesure ne dit qu'il y a un gain à prendre. Réversible de même.
- **Un réseau plus large, 768 unités.** Plus long que 17 h 23, −5 à +8 Elo estimés parce qu'il ralentit le moteur : sous le seuil de +10 que tu as fixé le 12 novembre. Je ne le conseille pas maintenant. Réversible de même.

## Conséquences

- **Si tu valides** : j'écris le script de la séance et je l'éprouve sans carte, y compris l'arrêt et la reprise, puis je te donne la commande. Tu la lances quand tu veux, et rien ne part sans toi.
- **Si tu refuses** : n10r16h512g reste le réseau du moteur, et je reviens avec une autre proposition quand un fait neuf la justifie.
- **Sans réponse** : rien n'est bloqué. Les matchs des changements de recherche continuent sur les runners, et ta carte reste libre.

## Recommandation

Valider.

Vérifié : n10r16h512g voit chaque position gardée 5,09 fois, compté sur les registres des données ; doubler la durée a payé trois fois sur trois, +14,74, +9,31 puis +5,43 Elo ; la durée ne change pas la vitesse du moteur.

Supposé : que ce gain existe encore ici. Il a décru à chaque doublement, ce qui donnerait environ +3 ; le petit nombre de passages par position plaide pour davantage. La reprise après une coupure n'est pas écrite : la recette s'y prête, puisque chaque étape avance en ligne droite, et je ne te donnerai la commande qu'une fois la reprise éprouvée.

## Réponses possibles

- `valider` — j'écris et j'éprouve la séance de 1 600 superlots, puis je te donne la commande
- `deux-reseaux` — je prépare plutôt les deux réseaux de 17 h 23, les sorties et le mélange de Leela
- `refuser` — aucun entraînement pour l'instant
- `contexte-insuffisant` — la demande me revient, et je la réécris en une demande qui la remplace
