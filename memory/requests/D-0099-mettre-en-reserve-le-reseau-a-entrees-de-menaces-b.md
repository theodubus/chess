<!-- socle: couche=demandes zone=publique -->
# D-0099 — Mettre en réserve le réseau à entrées de menaces (B-0117) sans l'entraîner, parce que son calcul ralentit trop le moteur ?

> date : 2026-12-22

## Décision demandée

Mettre en réserve, sans l'entraîner, le réseau à entrées de menaces : le moteur perdrait plus à le calculer qu'il ne peut espérer y gagner.

## Contexte

**Le projet.** chess, alias ShallowRed, est ton moteur d'échecs en Rust ; le but écrit est le meilleur Elo possible à toutes les cadences classiques. Son évaluation est un petit réseau de neurones, entraîné sur ta carte graphique et embarqué dans le programme.

**Le chantier.** L'étape en cours cherche la prochaine architecture de ce réseau. Le 15 décembre, tu as validé l'ordre des essais, où les entrées de menaces passaient avant un réseau plus large. Le 21 décembre, tu as arrêté l'essai d'avant, les couches cachées : entraîné d'abord, ce réseau-là évaluait mieux, mais sa lenteur lui faisait perdre 66 Elo.

**La question.** Pour ne pas répéter cela, j'ai mesuré la lenteur avant de demander ta carte. Elle est trop forte, et comme tu avais toi-même placé cet essai, l'écarter te revient.

Le détail. Aujourd'hui le réseau lit quelles pièces sont sur quelles cases. Les « entrées de menaces » lui diraient aussi quelle pièce en attaque quelle autre ; Stockfish les emploie depuis novembre 2025. Chaque coup change alors environ six de ces relations, en plus des deux ou trois lignes de calcul actuelles. Un prototype les tient à jour avec des poids nuls : il joue les mêmes coups que le moteur, donc seul le temps change.

- Mesuré : 1,77 fois le temps du moteur actuel, après une passe d'optimisation (1,87 avant).
- Pour compenser, le réseau devrait évaluer mieux d'environ 67 à 89 Elo à nombre de positions égal. L'espoir écrit en décembre était de 10 à 40.
- Chez Stockfish, les menaces n'ont rapporté que 2 à 4 Elo à l'entrée, et le reste du réseau avait été réduit au tiers pour les payer.

## Éléments cités

- B-0117@9a061e7a — le besoin d'entraîner ce réseau, puis sa variante à paires de pions.
- D-0080@1795bd89 — ta validation du 15 décembre, qui place cet essai avant un réseau plus large.
- B-0021@7ab3737d — l'essai des couches cachées, arrêté pour sa lenteur le 21 décembre.
- J-2026-12-22-Q@89c70818 — l'entrée du journal qui porte ces mesures, leur méthode et leurs limites.

## Où regarder

- [memory/journal/2026-12-17.md](https://github.com/theodubus/chess/blob/0d768c9ec72989c049b75b4a58f2d212be39c426/memory/journal/2026-12-17.md), entrée J-2026-12-22-Q : le tableau « Le temps », et le paragraphe « Ce que ça demande ».

## Options

- **Mettre en réserve** : aucun entraînement ; l'essai se rouvre si une optimisation ramène le coût sous 1,25 fois le temps actuel, ou si un réseau à l'évaluation plus chère est embarqué, à côté duquel ce surcoût pèserait moins. Effort nul, risque de manquer un gain que je juge peu probable, réversible à tout moment.
- **L'entraîner quand même** : pour connaître son vrai gain à positions égales. Effort : le programme d'entraînement à étendre, puis ta carte pendant plus de 17 h, la durée du dernier réseau, celui-ci étant plus lourd. Risque : un réseau perdant de plus. Réversible.

## Conséquences

- Si tu valides : B-0117 passe en réserve avec cette condition, et je te propose le prochain essai pour ta carte.
- Si tu refuses : j'étends le programme d'entraînement et je prépare la séance.
- Sans réponse : rien ne s'entraîne ; les matchs et les réglages en cours continuent.

## Recommandation

Mettre en réserve. Vérifié : le surcoût, au même arbre de recherche, contre un témoin, puis remesuré par un relecteur sans contexte ; la mise à jour des menaces, exacte sur 114 122 coups. Supposé : le gain à positions égales, que seul un entraînement dirait ; et qu'une optimisation plus poussée ne descendrait pas assez.

## Réponses possibles

- `valider` — le réseau à entrées de menaces passe en réserve, avec sa condition de réouverture.
- `refuser` — je prépare son entraînement malgré le surcoût.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
