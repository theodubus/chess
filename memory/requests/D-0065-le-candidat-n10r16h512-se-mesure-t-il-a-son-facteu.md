<!-- socle: couche=demandes zone=publique -->
# D-0065 — Le candidat N10r16h512 se mesure-t-il à son facteur des marges, 3,62, la valeur attendue du test des marges changée en conséquence ?

> date : 2026-12-11

## Décision demandée

Autoriser le test `les_marges_suivent_l_echelle_de_l_evaluation_qui_joue` à attendre le facteur 3,62 de N10r16h512 au lieu de 2,85, pour que ce réseau se mesure à son facteur comme le critère écrit avant sa sonde le demande.

## Contexte

**Le projet.** ShallowRed est ton moteur d'échecs en Rust, qui évalue les positions par un réseau de neurones (NNUE) entraîné sur ta carte graphique ; chaque nouveau réseau n'entre que s'il bat en match celui qui joue.

**Le chantier.** Le 12 nov., tu as validé l'ordre des pas d'architecture : seize seaux de roi d'abord (la première couche du réseau a un jeu de poids par groupe de cases du roi ; plus de groupes, une évaluation plus fine selon où est le roi), puis des couches cachées, puis la largeur ; un axe s'arrête quand son dernier pas ne démontre plus de gain. N10r16h512 (données « N10 », seize seaux, 512 neurones) est sorti de ta carte le 11 déc. à 1 h 05 ; le moteur rend ses évaluations comme ton entraîneur, à la tolérance près. Ce matin, sa perte sur des positions jamais apprises est sortie plus basse que celle du réseau qui joue, N10r10h512 (dix seaux), de 0,2 %, comme attendu. Reste son match contre lui : huit jobs d'environ cinq heures sur les runners GitHub.

**La question.** Avant le match, une sonde mesure si le candidat a besoin de marges plus larges. Elle dit oui, de justesse, et le test qui fige le facteur en place tombe dès qu'on le change. Changer une valeur attendue d'un test demande ta validation (la politique d'autonomie, point 2).

Le détail. Deux marges de la recherche sont écrites dans les unités de l'ancienne évaluation faite main : la fenêtre d'aspiration (la largeur du pari sur le score de l'itération suivante) et l'élagage delta (abandonner une prise qui ne peut pas remonter le score). Quand le réseau joue, elles sont multipliées par un facteur, aujourd'hui 2,85, qui appartient au réseau. La sonde fait jouer à chaque réseau quarante parties contre lui-même, puis rejoue des prises et des itérations tirées de ces parties : pour chaque marge, quel facteur ramène son taux d'erreurs à celui de l'évaluation faite main, mesuré en octobre. Ces facteurs ne se lisent pas tels quels (la référence faite main a changé depuis le choix de 2,85) : seul compte le rapport entre le candidat et le réseau qui joue, sondés dans les mêmes conditions. Le critère, écrit ce matin avant la sonde : si la moyenne géométrique des deux facteurs du candidat reste à ± 25 % de celle du réseau qui joue, il joue à 2,85 ; au-delà, il porte son propre facteur. Résultat : **× 1,269**. Il sort par l'élagage delta (× 4,2 contre × 2,9) ; l'aspiration tiendrait seule (× 2,00 contre × 1,80). Au facteur actuel, sur environ 430 prises que la marge élague dans chaque échantillon, le candidat en élague 5 à tort, le réseau qui joue aucune. Son facteur : 2,85 × 1,269 = 3,62.

**Le verdict tient à une seule prise.** Le facteur delta du candidat est celui où disparaît sa dernière prise fautive : une seule, entre × 4,0 et × 4,2. Disparue dès × 4,0, la moyenne serait à × 1,238, dans la plage, et le candidat jouerait à 2,85. Le même réseau qui joue, sondé le 29 nov. sur le code d'alors, rendait une moyenne 14 % plus haute qu'aujourd'hui. J'ai écrit le critère avec ± 25 % de tolérance et je l'applique tel quel plutôt que de l'élargir après coup ; c'est pourquoi `facteur-de-main` est une vraie option.

Le test (`engine/src/search.rs`) fige le facteur : `scaled_margin(ASPIRATION_DELTA)` attend 51 (18 × 2,85) et `scaled_margin(1_000)` attend 2 850 ; à 3,62, il rendrait 65 et 3 620. C'est le seul qui tombe : sur le candidat, 327 tests passent, le banc (le compte de nœuds de référence, à l'évaluation faite main) et le reste sont verts. Ta règle du 30 nov. ne couvre que la table où le moteur se confronte à l'entraîneur, pas ce test-ci.

Le candidat se commite puis se révoque aussitôt : `main` ne change pas avant le verdict, et le match mesure ce commit exact. Avant lui tourne le crible de mutation, qui vérifie que les tests attrapent toute modification du code. Le θ est le jeu de réglages de la recherche trouvé le 3 déc. par réglage automatique, à 2,85 ; après chaque embarquement, une campagne de réglage le refait sur le nouveau réseau.

## Éléments cités

- B-0020@cf22a023 — le besoin : entraîner et mesurer le réseau à seize seaux de roi, embarqué s'il gagne, sinon l'axe des seaux s'arrête.
- T-0052@70293f5b — la tâche bloquée : le candidat au code du jour et sa sonde des marges.
- F-0008@5756dec2 — le fait : le facteur des marges du réseau qui joue vaut 2,85.
- D-0039@22129744 — ta règle du 30 nov. : la table de confrontation du réseau embarqué se recopie sans redemander, rien d'autre.
- J-2026-12-11-F@e7897b78 — l’entrée du journal de ce matin : la perte, la sonde, le test qui tombe.

## Où regarder

- [La sonde, son critère et le test qui tombe](../journal/2026-12-7.md) (le septième fichier du journal de décembre) : la section « La sonde des marges, RELEVÉE à 7 h 52 », son tableau, et « Le candidat à 3,62 fait tomber un test ».
- [Le test, ligne 6809](https://github.com/theodubus/chess/blob/14a0e29c441dd5e619d740d887b5c0b3f335efa0/engine/src/search.rs#L6809) : les deux `assert_eq!` qui attendent 51 et 2 850.

## Options

- **Le candidat à 3,62, le test qui suit** (`valider`) : le test attend 65 et 3 620 dans le commit candidat, puis sur `main` si le candidat gagne. Effort : le match part dans l'heure. Risque : le match mesure le réseau ET des marges 27 % plus larges ; une défaite ne dira pas lequel a coûté, et arrête quand même l'axe des seaux, par ta règle du 12 nov. Réversible : un candidat perdant est déjà révoqué.
- **La même chose, et la règle** (`valider-et-regle`) : à chaque futur candidat que sa sonde fait sortir de la plage, ces deux valeurs suivent le facteur qu'elle donne, sans redemander ; tout autre changement de ce test reste à toi.
- **Le candidat au facteur de `main`** (`facteur-de-main`) : 2,85, le test intact. Risque : des marges que sa sonde juge trop serrées pour lui, un biais contre lui ; une défaite arrête l'axe de même. S'écarte du critère écrit avant, sur un verdict qui tient à une prise.
- **Les deux** (`les-deux`) : deux candidats, à 2,85 et à 3,62, huit jobs chacun, les seize que ton compte admet à la fois, le crible après eux ; s'ils gagnent tous deux, un troisième match les départage, cinq heures de plus. Le test change comme pour `valider`. Le seul qui sépare le réseau de ses marges.
- **Rien de tout cela** (`refuser`) : le test reste à 2,85 et le candidat ne se mesure pas ; je te propose autre chose.

## Conséquences

Si tu valides : le candidat se commite à 3,62, le test à 65 et 3 620, se révoque au commit suivant, les deux poussés ensemble ; le crible puis le match partent, relevés environ cinq heures plus tard. Gagnant, il est embarqué et F-0008 passe à 3,62 ; perdant, l'axe des seaux s'arrête, le verdict disant qu'il mêlait réseau et marges. Avec `facteur-de-main`, la même chose à 2,85, le verdict disant qu'il s'écarte du critère. Avec `les-deux`, le double de runners, et une réponse sur les marges en plus. Si tu refuses : B-0020 reste ouvert, je reviens avec une autre proposition. Sans réponse : rien ne part ; je travaille sur d'autres besoins, et le candidat se refait en quelques minutes, la sonde n'étant pas à refaire.

## Recommandation

`valider-et-regle`. Vérifié : la sonde, × 1,269, au-delà des ± 25 % écrits avant elle, à une prise près ; cinq prises fautives contre zéro au facteur actuel ; le seul test qui tombe. Supposé : que des marges plus larges servent ce réseau en partie ; personne n'a mesuré ce que vaut le facteur en Elo. Tenir le critère écrit avant la mesure garde la mesure honnête, et la campagne de réglage d'après l'embarquement refera les marges de toute façon. `les-deux` en apprend le plus, au double du coût.

## Réponses possibles

- `valider` — le test attend 65 et 3 620 pour N10r16h512, dans son commit candidat puis sur `main` s'il gagne ; le match part.
- `valider-et-regle` — la même chose, plus la règle : ces deux valeurs suivent désormais le facteur que la sonde donne à chaque candidat, sans redemander.
- `facteur-de-main` — le candidat se mesure à 2,85, le test intact, contre le critère écrit avant.
- `les-deux` — deux candidats, 2,85 et 3,62, seize jobs ; le test change pour le second.
- `refuser` — le test reste tel quel, le candidat ne se mesure pas encore ; une autre proposition suit.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
