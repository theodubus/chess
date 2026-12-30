<!-- socle: couche=demandes zone=publique -->
# D-0137 — Laisser le réseau à menaces devenir celui qui joue, et adapter les six tests que sa largeur fait tomber

> date : 2026-12-30

## Décision demandée

Autoriser six tests à suivre la largeur du nouveau réseau, dont un qui ne vérifiera plus rien tant qu'elle n'est pas de 512, pour que ce réseau devienne celui qui joue.

## Contexte

**Le projet.** ShallowRed est ton moteur d'échecs en Rust ; l'agent cherche le meilleur Elo possible, à toutes les cadences, et mesure chaque changement par un match.

**Le chantier.** Le moteur juge une position avec un réseau de neurones que ta carte graphique entraîne. Le dernier, que tu as entraîné dans la nuit du 29 au 30 décembre, voit en plus quelles pièces en attaquent d'autres : c'est le « réseau à menaces ». Il est plus étroit, 384 unités au lieu de 512, parce que ces menaces coûtent du temps.

**La question.** Il vient de battre le réseau qui joue : **+4,59 Elo, à 2,76 près, sur 16 800 parties à 8 s + 0,08 s**. Le critère écrit avant le match dit qu'il entre. Mais six tests supposent 512 unités, et un test ne change qu'avec ton accord.

**Un test cesse de vérifier quelque chose :**
1. `n10r16h512l_requantifie_evalue_comme_son_entraineur` relit un ancien réseau d'essai, à couches supplémentaires, une forme que nous n'employons pas : elle n'a pas fait gagner. Ce réseau a 512 unités, et un moteur bâti pour 384 ne peut pas le lire. Le test s'arrêterait donc sans rien vérifier, et reprendrait seul si un réseau de 512 unités rejoue. D'autres tests couvrent cette forme, avec des réseaux tirés au hasard.

**Cinq continuent de vérifier la même chose :**

2. `un_reseau_a_seize_seaux_a_la_taille_calculee_a_la_main` et
3. `un_reseau_a_seize_seaux_de_sortie_se_lit_seau_par_seau` : une taille de fichier de plus, celle de 384 unités ; les tailles déjà écrites ne bougent pas.
4. `un_fichier_tronque_est_une_erreur` et
5. `un_reseau_d_une_autre_architecture_est_refuse` : ils lisent un de nos réseaux de 384 unités au lieu d'un de 512.
6. `l_ecart_apparie_d_un_reseau_a_lui_meme_est_nul` : de même, et le second réseau qu'il compare devient un fichier rempli de zéros, faute d'en avoir un vrai à cette largeur.

Aucun ne porte sur une règle du jeu. La table qui confronte le réseau à son entraîneur est recopiée de sa sortie, comme tu l'as autorisé le 30 novembre pour chaque réseau.

**À savoir** : la page web du moteur s'alourdit, 21 Mo à télécharger, le nouveau réseau pesant 32 Mo au lieu de 13. Elle joue exactement comme le binaire, vérifié.

## Éléments cités

- T-0210@4b8f8d8e — la tâche ouverte qui juge ce réseau et le fait entrer
- J-2026-12-30-AA@a8e8d353 — le verdict du match, ses douze lots et le critère écrit avant
- D-0039@22129744 — ton accord du 30 novembre pour recopier la confrontation de chaque réseau embarqué

## Où regarder

- [L'entrée prête](https://github.com/theodubus/chess/blob/29de3cec5157781e07caf3e1487cec8c9010a9f5/tools/attic/t0210-embarquement-n10r16h384mg400.patch) : vérifier que, parmi les tests qui existaient, seuls les six nommés changent, la table de confrontation mise à part ; un septième, `seize_seaux_de_roi_se_lisent_a_leur_disposition`, reçoit deux vérifications de plus.
- [Le journal du jour](https://github.com/theodubus/chess/blob/29de3cec5157781e07caf3e1487cec8c9010a9f5/memory/journal/2026-12-33.md), entrée J-2026-12-30-AA : le tableau des douze lots.

## Options

- **`valider`** : le réseau à menaces devient celui qui joue, avec ces six tests adaptés. Effort nul pour toi. Risque faible : un seul test perd son objet, sur une forme que nous n'employons pas. Réversible en annulant un commit.
- **`refuser`** : le réseau d'aujourd'hui continue de jouer. Effort nul, réversible par une demande neuve.

## Conséquences

Si tu valides, il entre dès que la vérification automatique passe. Si tu refuses, le gain reste dehors, et la même question reviendra pour tout réseau dont la largeur n'est pas 512. Sans réponse, l'entrée attend ; les matchs et l'entraînement en cours sur ta carte continuent. Si ce dernier, à 512 unités, gagne à son tour, le premier test reprend de lui-même.

## Recommandation

`valider`. **Vérifié** : le gain, sur les douze lots réunis ; +22,27 Elo, à 5,48 près, à 60 s + 0,6 s contre un réseau de même entraînement sans menaces ; la suite de tests passe avec l'entrée, et les trois derniers de la liste passent aussi à 512 unités. **Supposé** : que le gain contre le réseau d'aujourd'hui tienne en partie longue ; je n'ai pas joué ce match-là.

## Réponses possibles

- `valider` — les six tests nommés sont adaptés comme décrit, et le réseau à menaces devient celui qui joue
- `refuser` — le réseau à menaces n'entre pas, et son verdict s'inscrit au journal
- `contexte-insuffisant` — la demande me revient, et je la réécris en une demande qui la remplace
