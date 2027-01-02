<!-- socle: couche=demandes zone=publique -->
# D-0143 — Laisser entrer dans le moteur les cinq gagnants de la recherche, et adapter les huit tests qu'ils font tomber

> date : 2027-01-02

## Décision demandée

Autoriser huit tests du moteur à être adaptés, comme décrit plus bas, pour que cinq réglages de recherche qui ont gagné leur match ensemble entrent dans le moteur.

## Contexte

**Le projet.** ShallowRed est ton moteur d'échecs en Rust ; l'agent cherche le meilleur Elo possible, à toutes les cadences, et mesure chaque changement par un match contre la version d'avant.

**Le chantier.** Une file de matchs essaie depuis décembre des dizaines d'idées sur la recherche, la partie du moteur qui explore les coups. Trois gagnants sont déjà entrés le 31 décembre, avec ton accord du 30. Cinq autres ont suivi, réunis dans une version commune :
- **l'échelle matérielle** : l'évaluation se tasse à mesure que les pièces s'échangent ;
- **le remplacement en table** : un résultat neuf remplace plus volontiers l'ancien de la même position ;
- **la continuation amortie** : les bonnes notes d'un coup saturent selon tout ce qu'on sait de lui, pas selon une seule note ;
- **la fuite** : une pièce attaquée par une moins chère voit ses coups de retrait essayés plus tôt ;
- **la profondeur abaissée** : une fois un bon coup trouvé, les suivants se cherchent un peu moins loin.

**La question.** Cette version commune a gagné : +12,29 Elo, à 2,49 près, à 8 s + 0,08 s, et +11,98, à 5,16 près, à 60 s + 0,6 s. L'écrire dans le moteur fait tomber huit tests, et un test ne change qu'avec ton accord. Un dernier match tourne en même temps, qui dira si la fuite mérite sa place ; il ne change pas ta réponse.

**Les huit tests**, avant → après :
1. `chaque_etage_note_ses_coups_comme_la_regle` : la note attendue d'un coup compte aussi la fuite. Ce qu'il exige, que deux calculs s'accordent, ne change pas.
2. `les_etages_rendent_leurs_coups_dans_lordre` : l'ordre attendu compte aussi la fuite, et chaque note prend son vrai poids.
3. `la_gravite_borne_chaque_note_sans_toucher_aux_autres` : deux notes à leur plafond, 29 952, redescendent à 28 163 au lieu d'y rester, puisqu'elles s'amortissent désormais ensemble.
4. `le_malus_punit_les_tranquilles_essayes_et_reste_borne` : de même, une note au plancher remonte de −29 952 à −29 805.
5. `la_racine_ne_s_etend_jamais` : le test écrit lui-même dans la table l'entrée profonde dont il a besoin, que la recherche n'y laisse plus.
6. `la_racine_se_cherche_a_sa_profondeur_meme_sans_coup_de_la_table` et
7. `le_coup_d_une_entree_de_quiescence_n_empeche_pas_l_iir` : ils cherchent sous une fenêtre où la profondeur abaissée ne joue pas, pour continuer de lire la profondeur qu'ils contrôlent. Leurs valeurs attendues ne changent pas.
8. `une_borne_de_mat_heritee_ne_sort_jamais_de_la_plage` : il cherche à la profondeur 9 au lieu de 6. Sur cette position, et avec l'ancienne évaluation écrite à la main, le mat subi en un coup se voit à la neuvième itération au lieu de la cinquième.

Aucun test ne disparaît, et dix s'ajoutent. Le nombre de nœuds de référence change aussi, ce que tu as autorisé le 21 décembre pour tout changement de recherche.

Si la fuite perd sa place, elle sort avant l'entrée, et les deux premiers tests restent comme ils sont.

## Éléments cités

- T-0220@b60f68db — la tâche ouverte qui réunit les cinq réglages, les mesure ensemble et les fera entrer
- J-2027-01-02-C@cd7641aa — les deux matchs gagnés du groupe, et le match de retrait de la fuite écrit avant de partir
- J-2027-01-01-D@ee2d8d50 — la version commune : ce qu'elle change, son coût, sa relecture et ses critères
- D-0095@cbd993f7 — ton accord du 21 décembre pour recopier le nombre de nœuds à chaque changement de recherche

## Où regarder

- [La rustine prête](https://github.com/theodubus/chess/blob/f301b01db395f4e8c3e805ccf6d21141751d73f6/tools/attic/t0220-entree-du-groupe.patch) : vérifier que, parmi les tests qui existaient, seuls les huit nommés changent, le nombre de nœuds et un paramètre ajouté aux écritures de la table mis à part.

## Options

- **`valider`** : les cinq réglages entrent, ou quatre si la fuite perd sa place, avec ces tests adaptés. Effort nul pour toi. Risque faible : ce que chaque test protège reste protégé. Réversible en annulant un commit.
- **`refuser`** : les réglages restent dehors, avec leur gain. Effort nul, réversible par une demande neuve.

## Conséquences

Si tu valides, ils entrent dès le match de retrait lu, sans doute cette nuit, et la file de matchs repart sur cette version plus forte. Si tu refuses, le moteur reste tel quel et les verdicts restent au journal. Sans réponse, l'entrée attend ; les matchs suivants se préparent quand même sur cette version.

## Recommandation

`valider`. **Vérifié** : la version écrite explore exactement le même arbre que celle qui a gagné, sur 200 positions et 23 749 044 nœuds ; les 447 tests de la bibliothèque du moteur passent avec les huit adaptés, et ces huit-là seulement tombent sinon ; le huitième échoue bien quand je retire la règle qu'il protège. **Supposé** : rien sur le gain, mesuré aux deux cadences ; seule la part de la fuite est encore inconnue.

## Réponses possibles

- `valider` — les huit tests nommés sont adaptés comme décrit, et les réglages entrent, la fuite selon son match de retrait
- `refuser` — les réglages n'entrent pas, et leurs verdicts s'inscrivent comme des bornes
- `contexte-insuffisant` — la demande me revient, et je la réécris en une demande qui la remplace
