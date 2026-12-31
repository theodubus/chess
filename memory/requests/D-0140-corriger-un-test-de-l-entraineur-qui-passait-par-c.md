<!-- socle: couche=demandes zone=publique -->
# D-0140 — Corriger un test de l'entraîneur qui passait par chance, pour que le réseau à menaces devienne celui qui joue

> date : 2026-12-31

## Décision demandée

Autoriser la correction d'un septième test, `le_moteur_a_huit_bits_evalue_les_couches_comme_l_entraineur`, pour que le réseau à menaces, que tu as déjà accepté, devienne celui qui joue.

## Contexte

**Le projet.** ShallowRed est ton moteur d'échecs en Rust ; l'agent cherche le meilleur Elo possible, à toutes les cadences, et mesure chaque changement par un match.

**Le chantier.** Le moteur juge une position avec un réseau de neurones que ta carte graphique entraîne. Le « réseau à menaces », qui voit quelles pièces en attaquent d'autres, a battu celui qui joue de +4,59 Elo, à 2,76 près. Le 30 décembre au soir, tu as accepté qu'il entre, avec six tests à adapter à sa largeur, 384 unités au lieu de 512.

**La question.** J'en avais oublié un septième. Il vit dans le programme d'entraînement, qui se compile à part et que mes vérifications ne lançaient pas ; la vérification automatique de GitHub l'a trouvé cette nuit. Un test ne change qu'avec ton accord.

**Ce que ce test vérifie.** Il fabrique un réseau aux poids tirés au hasard, d'une forme « à couches » que nous ne jouons pas, et compare la note que lui donne le moteur à celle de l'entraîneur. Il exige que l'écart ne dépasse jamais 16 centièmes de pion. À 384 unités, il monte à 46,7.

**Le moteur ne se trompe pas ; c'est le test qui passait par chance.** Il n'essayait qu'un seul tirage. Je l'ai rejoué sur douze : à 512 unités, la largeur d'aujourd'hui, 10 tirages sur 12 le font tomber aussi, pour une des deux formes. Un réseau au hasard donne parfois un gros écart d'arrondi sur une position, sans qu'aucune pièce du calcul soit mal rangée.

**La correction, avant → après :**
- avant : un tirage, et l'écart de chaque position sous 16 ;
- après : cinq tirages, et **l'écart médian de chaque position sous 16**. Les trois bornes du test, 5, 16 et 30, ne bougent pas. Un hasard isolé s'efface ; une vraie erreur, présente à chaque tirage, reste ;
- en plus, un contrôle que le test n'avait pas : une petite partie du réseau est abîmée exprès, et le test doit le voir.

## Éléments cités

- D-0137@1ad4abaa — ta réponse du 30 décembre, qui accepte le réseau à menaces et ses six tests adaptés
- T-0210@c34b57a3 — la tâche ouverte qui juge ce réseau et le fera entrer
- J-2026-12-31-F@6526b1e2 — les douze tirages, aux deux largeurs, et la mesure du test corrigé

## Où regarder

- [La correction](https://github.com/theodubus/chess/blob/aa9f083ebb923fdbcfa7c36f11075c106c0625a7/tools/attic/t0210-confrontation-huit-bits.patch) : vérifier que les bornes 5, 16 et 30 sont les mêmes des deux côtés, et qu'aucun autre test n'est touché.

## Options

- **`valider`** : le test est corrigé comme décrit, et le réseau à menaces devient celui qui joue. Effort nul pour toi. Risque faible : le test voit mieux qu'avant une vraie erreur. Réversible en annulant un commit.
- **`refuser`** : le test reste tel quel et le réseau d'aujourd'hui continue de jouer. Effort nul, réversible par une demande neuve.

## Conséquences

Si tu valides, le réseau à menaces entre dès que la vérification automatique passe. Si tu refuses, son gain reste dehors, et la même question reviendra pour tout réseau de 384 unités. Sans réponse, il attend ; les matchs de la file et l'entraînement sur ta carte continuent.

## Recommandation

`valider`. **Vérifié** : avec la correction, la pire position donne 9,6 centièmes à 384 unités et 7,5 à 512, pour 16 admis ; une petite partie abîmée en donne de 57 à 150, donc se voit ; les 23 tests du programme d'entraînement passent aux deux largeurs. **Supposé** : rien qui touche au jeu, le réseau qui entre n'ayant pas de couches.

## Réponses possibles

- `valider` — le test `le_moteur_a_huit_bits_evalue_les_couches_comme_l_entraineur` est corrigé comme décrit, et le réseau à menaces devient celui qui joue
- `refuser` — le test ne change pas, et le réseau à menaces n'entre pas
- `contexte-insuffisant` — la demande me revient, et je la réécris en une demande qui la remplace
