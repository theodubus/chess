<!-- socle: couche=demandes zone=publique -->
# D-0108 — Autoriser le candidat de T-0135 à chercher plus profond dans cinq tests, le temps de son match, sans changer ce qu'ils exigent

> date : 2026-12-23

## Décision demandée

Autoriser le candidat de T-0135 à changer la profondeur de recherche de cinq tests, nommés plus bas, sans toucher à ce qu'ils vérifient : le temps de son match, puis pour de bon s'il gagne.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust, qui parle UCI, le protocole standard entre moteurs et interfaces ; l'agent cherche le meilleur Elo possible et mesure chaque changement par un match avant de le faire entrer.

**Le chantier.** Depuis le 14 décembre, il essaie les techniques de recherche de Stockfish 19 que le moteur n'a pas. Une dizaine de candidats attendent leur match dans une file. Celui-ci, le dernier, cherche deux plis moins profond les coups qui suivent un coup déjà jugé meilleur que les précédents. À l'écran, il réduit de 13 % le travail de la recherche à la profondeur jouée en partie. Il est écrit et vérifié ; il reste à le commiter, à l'annuler aussitôt par un second commit, puis à lancer son match.

**La question.** Un candidat ne se commite que si tous les tests passent. Or cinq tests cherchent un mécanisme à une profondeur fixe, la moins chère où il se voyait. Ce candidat le repousse deux ou trois plis plus loin : à l'ancienne profondeur, ces tests ne voient plus rien et tombent. Dans l'un d'eux, la profondeur est écrite dans la ligne d'assertion, et le contrôle refuse le commit sans ton accord. Le 21 décembre, tu as autorisé chaque candidat à recopier le nombre de nœuds du banc, et cela seulement.

Un **pli** est un demi-coup de profondeur. Le **banc** cherche six positions fixes. L'**extension négative** cherche un pli plus court un coup qui n'est pas seul à tenir.

Les cinq tests, profondeur avant et après ; ce que chacun exige ne change pas :
1. `chaque_extension_change_l_arbre_du_banc` : 9 → 10. Couper chaque extension doit changer le nombre de nœuds du banc. C'est lui que le contrôle refuse.
2. `l_extension_negative_raccourcit_l_arbre` : 10 → 13. L'arbre avec elle doit être plus petit que sans elle, sur 102 positions.
3. `le_commutateur_coupe_toute_extension_negative` : 10 → 12. Le réglage qui la coupe doit la couper partout.
4. `le_fil_principal_publie_ses_noeuds_lui_aussi` : 9 → 11. Il faut assez de nœuds pour que le fil principal publie son compte.
5. `un_auxiliaire_tient_le_budget_sur_le_total_de_tous_les_fils` : 9 → 11. Il faut plus de 10 000 nœuds pour atteindre le budget.

## Éléments cités

- T-0135@3e22ea65 — la tâche : mesurer la profondeur abaissée de deux plis après un relèvement du meilleur score.
- J-2026-12-23-BJ@26a1aaff — la mesure de l'extension négative, sur le moteur actuel puis sous le candidat, de la profondeur 9 à la 14.
- J-2026-12-23-BB@e1c2f75e — l'écran du candidat, et son match écrit d'avance.
- D-0095@cbd993f7 — ta validation du 21 décembre : chaque candidat recopie le nombre de nœuds du banc dans un seul test.

## Où regarder

- [La rustine du candidat](https://github.com/theodubus/chess/blob/2dcce8c1659c642f9f3eae3d2683194f6ec94c5a/tools/attic/t0135-profondeur-abaissee.patch) : vérifier que, dans ces cinq tests, seuls la profondeur et les commentaires changent.

## Options

- **`valider`** : le candidat est commité avec ces cinq profondeurs, annulé aussitôt, et son match prend la dernière place de la file ; s'il gagne, elles restent. Effort nul pour toi. Risque faible : les tests cherchent plus loin, pas moins ; la vérification complète coûte une vingtaine de secondes de plus. Réversible en annulant un commit.
- **`refuser`** : le candidat reste à l'attic, le dossier des essais gardés, sans match. Effort nul, aucun risque, réversible par une demande neuve ; un gain possible reste inconnu.

## Conséquences

Si tu valides, le candidat rejoint la file dans le tour qui suit. Si tu refuses, la tâche se ferme sans mesure. Sans réponse, il attend, et rien d'autre n'est retardé : une dizaine de matchs passent avant lui, soit une quinzaine d'heures au moins.

## Recommandation

`valider`. **Vérifié** : aux profondeurs nouvelles, les cinq tests passent aussi sur l'arbre du moteur actuel, et la vérification complète passe sous le candidat. Pour l'extension négative, le test y gagne : l'arbre rétrécit de 18 % à la profondeur 13 sur le moteur actuel, contre 4 % à la 10. **Supposé** : que le candidat gagne des Elo. J'en attends −4 à +7, vers +1, sans grande confiance.

## Réponses possibles

- `valider` — le candidat de T-0135 change la profondeur de ces cinq tests, le temps de son match, et la garde s'il gagne.
- `refuser` — la tâche se ferme sans match.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
