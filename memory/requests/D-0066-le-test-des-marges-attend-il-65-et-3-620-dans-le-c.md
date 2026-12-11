<!-- socle: couche=demandes zone=publique -->
# D-0066 — Le test des marges attend-il 65 et 3 620 dans le candidat B de N10r16h512, au facteur 3,62, et sur main s'il est embarqué ?

> date : 2026-12-11

## Décision demandée

Autoriser le test `les_marges_suivent_l_echelle_de_l_evaluation_qui_joue` (`engine/src/search.rs`) à attendre 65 et 3 620 au lieu de 51 et 2 850, dans le candidat B de N10r16h512, puis sur `main` si ce candidat est embarqué.

## Contexte

**Le projet.** ShallowRed est ton moteur d'échecs en Rust, qui évalue les positions par un réseau de neurones entraîné sur ta carte graphique ; un nouveau réseau n'entre que s'il bat en match celui qui joue.

**Le chantier.** Ce 11 décembre, tu as choisi de mesurer le réseau à seize seaux de roi, N10r16h512, deux fois contre le réseau qui joue : le candidat A avec les marges de recherche au facteur actuel, 2,85, et le candidat B à 3,62, le facteur que sa sonde demande. Tu as répondu « Ok les deux » à la demande précédente. Le candidat A est prêt et ses huit jobs de match partent maintenant.

**La question.** Le candidat B change la valeur d'un test, et le garde-fou du projet n'accepte qu'une réponse `valider` pour l'autoriser : ta réponse `les-deux` le disait dans son texte, mais ne l'autorise pas. C'est une faute de conception de ma demande précédente, qui offrait le changement sous une autre réponse que `valider`.

Le détail. Le test vérifie que les marges de recherche sont multipliées par le facteur quand le réseau joue. Il en fige la valeur : `scaled_margin(ASPIRATION_DELTA)` attend 51, soit 18 × 2,85, et `scaled_margin(1_000)` attend 2 850. Au facteur 3,62, ce sont 65 et 3 620, et les messages des deux assertions passent de « × 2,85 » à « × 3,62 ». Rien d'autre ne change dans ce test : ni ce qu'il vérifie, ni sa rigueur. Le candidat B est commité puis révoqué aussitôt : `main` ne change pas avant le verdict du match. S'il gagne, la révocation est révoquée, et ces deux valeurs arrivent sur `main` avec le facteur.

## Éléments cités

- D-0065@d5ae8f4e — la demande précédente : à quel facteur N10r16h512 se mesure ; ta réponse, « Ok les deux ».
- T-0052@70293f5b — la tâche qui écrit les candidats et qui attend cette réponse pour le candidat B.
- J-2026-12-11-H@0ed838c2 — l'entrée du journal qui consigne ta réponse « Ok les deux ».

## Où regarder

- [Le test, ligne 6809](https://github.com/theodubus/chess/blob/14a0e29c441dd5e619d740d887b5c0b3f335efa0/engine/src/search.rs#L6809) : les deux `assert_eq!` qui attendent 51 et 2 850.

## Options

- **Autoriser** (`valider`) : le candidat B se commite avec le test à 65 et 3 620, se révoque au commit suivant, et ses huit jobs partent derrière ceux du candidat A, à quelques dizaines de minutes d'écart. Effort : nul pour toi. Risque : aucun pour `main` tant que B n'a pas gagné. Réversible.
- **Refuser** (`refuser`) : seul le candidat A se mesure, au facteur 2,85 ; c'est l'option `facteur-de-main` de la demande précédente.

## Conséquences

Si tu valides : les deux matchs tournent, comme tu l'as choisi, et le verdict est attendu environ cinq heures après le départ de B. Si tu refuses : seul A se mesure, et un échec de A ne dira pas si ses marges l'ont handicapé. Sans réponse : A tourne seul ; B attend ta réponse, sans rien bloquer d'autre.

## Recommandation

`valider`. Vérifié : le test ne fait que figer la valeur du facteur, et c'est le seul que le candidat B fait tomber (327 autres verts). Supposé : rien ; la question est de forme, ton choix des deux matchs étant déjà fait.

## Réponses possibles

- `valider` — le test attend 65 et 3 620 dans le candidat B, et sur `main` s'il est embarqué ; ses huit jobs partent.
- `refuser` — le test reste à 51 et 2 850 ; seul le candidat A se mesure.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
