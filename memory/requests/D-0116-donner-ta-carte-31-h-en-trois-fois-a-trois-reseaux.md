<!-- socle: couche=demandes zone=publique -->
# D-0116 — Donner ta carte ~31 h, en trois fois, à trois réseaux courts qui disent quelle forme mérite l'entraînement long

> date : 2026-12-25

## Décision demandée

Donner ta carte environ 31 h, coupables en trois nuits, pour entraîner trois réseaux à moitié de la durée habituelle.

## Contexte

**Le projet.** ShallowRed est ton moteur d'échecs en Rust. Il juge une position par un petit réseau de neurones, embarqué dans le binaire et entraîné sur ta carte graphique, la seule qui le puisse.

**Le chantier.** Trouver le meilleur réseau possible. Dans la nuit du 24 au 25 décembre, tu as refusé un entraînement de 35 h : tu voulais d'abord de la recherche moins chère, qui apprenne ce que doit être le réseau, et l'entraînement long à la fin.

**La question.** J'ai cherché où passe le temps du moteur, et accéléré le réseau. Un réseau plus large, fermé la veille parce que trop lent, redevient jouable. Il reste à savoir s'il est plus fort, et seul un entraînement le dit.

Un superlot, c'est 100 millions de positions montrées au réseau. Celui qui joue, n10r16h512g, en a vu 800. Ces trois-là en verraient 400, sur les mêmes données, déjà sur ton portable.

| réseau | ce qui change | carte | ce qu'il apprend |
|---|---|---|---|
| la base | rien, que la durée | 8 h 42 | si la durée bride notre réseau, donc si l'entraînement long vaut ses heures |
| le large | 768 neurones cachés au lieu de 512 | ~13 h 45 | si la largeur paie, malgré × 1,098 du temps de calcul |
| les sorties | 16 jeux de poids finaux selon le nombre de pièces, au lieu de 8 | 8 h 42 | si ce réglage, gratuit en vitesse, rapporte |

Le large et les sorties se jouent contre la base, à durée égale. Aucun n'est fait pour entrer tel quel dans le moteur : ils choisissent la forme de l'entraînement long.

## Éléments cités

- J-2026-12-25-M@2eb489ea — l'entrée du journal qui mesure le coût du réseau large et détaille la séance
- T-0157@8fec5ca0 — la tâche ouverte sur ta demande de recherche moins chère, que cette séance remplit

## Où regarder

- [Le journal du jour](https://github.com/theodubus/chess/blob/claude/blissful-ptolemy-7o1rt8/memory/journal/2026-12-23.md), entrée J-2026-12-25-M : le second tableau, qui donne l'attendu de chaque réseau et ce qu'il décide.

## Options

- **Les trois réseaux courts, ce que je conseille.** ~31 h en trois fois. Effort pour toi : une commande par nuit, le portable sur secteur et capot ouvert. Risque : aucun ne gagne, et on sait alors que ni la largeur ni les sorties ne pressent. Réversible : rien n'entre dans le moteur.
- **La base et le large seulement.** ~22 h 30. On perd la réponse sur les sorties, la moins prometteuse des trois. Même effort, même risque, réversible.
- **Le large tout de suite à 800 superlots.** ~27 h 30, contre le réseau qui joue. S'il gagne, il entre aussitôt ; mais on n'apprend rien sur la durée, et c'est déjà un entraînement long. Risque plus grand sur un seul essai, réversible.

## Conséquences

- **Si tu valides** : j'écris le script, je l'éprouve sans carte, puis je te donne la commande. Rien ne part sans toi.
- **Si tu refuses** : le réseau actuel reste, et je reviens quand un fait neuf le justifie.
- **Sans réponse** : rien n'est bloqué, les matchs de recherche continuent.

## Recommandation

Valider.

**Vérifié** : le réseau large coûte × 1,098 du temps, mesuré sur quatre machines ; doubler la durée a payé trois fois sur trois, +14,74, +9,31 puis +5,43 Elo.

**Supposé** : le large rapporterait −4 à +9 Elo contre la base, les sorties −3 à +4, confiance faible. Un réseau plus large demande plus d'entraînement : un échec à 400 superlots ne prouverait pas qu'il échoue à 800.

## Réponses possibles

- `valider` — je prépare les trois réseaux courts
- `deux-reseaux` — je prépare la base et le large seulement
- `large-800` — je prépare le réseau large à 800 superlots
- `refuser` — aucun entraînement pour l'instant
- `contexte-insuffisant` — la demande me revient, et je la réécris en une demande qui la remplace
