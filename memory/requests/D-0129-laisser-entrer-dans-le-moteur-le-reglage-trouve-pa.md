<!-- socle: couche=demandes zone=publique -->
# D-0129 — Laisser entrer dans le moteur le réglage trouvé par la campagne SPSA élargie, et changer les valeurs que ses tests figent

> date : 2026-12-27

## Décision demandée

Autoriser quinze tests à changer leurs valeurs attendues, nommés plus bas, pour que le réglage qui gagne 14 Elo entre dans le moteur si son contrôle en partie longue ne le contredit pas.

## Contexte

**Le projet.** ShallowRed est ton moteur d'échecs en Rust ; l'agent cherche le meilleur Elo possible, à toutes les cadences, et mesure chaque changement par un match.

**Le chantier.** Régler ensemble trente-six constantes de la recherche, par SPSA : des milliers de paires de parties entre deux copies du moteur aux réglages écartés en sens opposés, dont les scores donnent la pente à suivre. Deux campagnes plus petites ont donné +10 puis +2 Elo en décembre, et tu as validé leurs tests de la même façon.

**La question.** Son réglage a gagné son match ce soir : **+14,4 Elo, à 1,8 près, sur 33 600 parties à 8 s + 0,08 s**, trois fois ce que j'attendais. Tu as validé hier qu'il joue ensuite un contrôle à 60 s + 0,6 s avant d'entrer ; il est en tête de la file. L'écrire dans le moteur fait tomber quinze tests qui recopient les anciennes valeurs, et une valeur attendue ne change qu'avec ton accord. Je te le demande maintenant pour ne pas attendre ensuite.

Le **banc** cherche six positions fixes ; son nombre de nœuds est l'empreinte de l'arbre de recherche. Aucun de ces tests ne porte sur une règle du jeu.

**Douze tests recopient une valeur du réglage**, avant → après :
1. `sans_variable_les_reglages_valent_leur_defaut` : 97 → 98, 137 → 144, 19 → 20, 90 → 74, 14 → 9, 194 → 200, 78 → 82, 225 → 227.
2. `la_marge_de_futilite_croit_avec_la_profondeur` : 156 → 164 à la profondeur 1, 251 → 264 à la 6.
3. `les_marges_suivent_l_echelle_de_l_evaluation_qui_joue` : 14 → 9, et 39 → 25 au réseau.
4. `la_correction_somme_ses_tables_a_leurs_poids` : 7 685 → 7 313, 7 495 → 7 168, 9 144 → 8 796, 6 469 → 5 732.
5. `la_reduction_du_coup_nul_croit_avec_la_profondeur` : 4 → 5 plis à la profondeur 5, 9 → 10 à la 20.
6. `le_bonus_d_historique_suit_la_profondeur_et_se_borne` : 129 → 241, 475 → 612, 1 513 → 1 598, le plafond 1 607 → 1 598 .
7. `le_malus_punit_les_tranquilles_essayes_et_reste_borne` : le bonus entier → 471, ses 77 %.
8. `le_seuil_de_compte_croit_avec_la_profondeur` : la base plus 4 → plus 3, plus 9 → plus 7.
9. `le_seuil_de_compte_se_divise_par_deux_quand_la_position_se_degrade` : la moitié de la base plus 9 → plus 7.
10. `une_capture_perdante_se_saute_selon_la_profondeur` : une dame perdue se saute jusqu'à la profondeur 9 → 11, une tour jusqu'à la 4 → 5.
11. `larbre_de_recherche_ne_bouge_pas_en_silence` : 29 283 → 36 289 nœuds au banc.
12. `chaque_parametre_d_un_etat_est_un_reglage_du_moteur` : 5 699 → 5 887, et avec lui les états de départ des campagnes, `tools/spsa/n19.txt` et `tools/spsa/elargie.txt`.

**Trois changent leur mise en place, pas ce qu'ils exigent** :
13. `l_etage_tranquille_ordonne_par_papillon_plus_continuation` : une note de départ, 101 → 120, les historiques n'ayant plus le même poids.
14. `la_futilite_inverse_lit_la_valeur_de_la_table_dans_le_sens_de_sa_borne` : sa marge se calcule avec le terme neuf du réglage.
15. `le_pari_est_le_deuxieme_coup_de_la_variante_puis_celui_de_la_table` : cherche à la profondeur 6 au lieu de 5, où la variante n'avait plus qu'un coup.

Un seizième, `larbre_de_la_profondeur_7_est_celui_qu_annonce_la_doc`, ne change pas : il lit `README.md` et `AGENTS.md`, où 53 301 devient 63 996. Aucun test ne disparaît ; six s'ajoutent, sur ce que le réglage apporte de neuf.

## Éléments cités

- J-2026-12-27-AD@96bba57d — le verdict du match, ses vingt-quatre lots, le contrôle long
- J-2026-12-27-D@a9785f96 — les trente-six valeurs, départ et arrivée
- T-0179@40069196 — la tâche ouverte qui porte la campagne, et qui fera entrer le réglage

## Où regarder

- [La rustine prête](https://github.com/theodubus/chess/blob/d20f54eadfcd909fce2d08f8405b91086f2ea248/tools/attic/t0179-entree-du-theta.patch) : vérifier que les tests nommés ne changent que comme listé plus haut.
- [Le journal du jour](https://github.com/theodubus/chess/blob/d20f54eadfcd909fce2d08f8405b91086f2ea248/memory/journal/2026-12-29.md), entrée J-2026-12-27-AD : le tableau des vingt-quatre lots.

## Options

- **`valider`** : si le contrôle long ne montre pas une perte, le réglage entre en un commit avec ces valeurs. Effort nul pour toi. Risque faible : l'arbre est celui du candidat qui a gagné, nœud pour nœud. Réversible en annulant un commit.
- **`refuser`** : le réglage reste dehors, et 14 Elo avec lui. Effort nul, réversible par une demande neuve.

## Conséquences

Si tu valides, il entre dès le contrôle lu, et le réglage de la pendule part aussitôt de cette base. Si tu refuses, rien ne change dans le moteur, et la pendule part de la base actuelle. Sans réponse, le contrôle long se joue quand même, puis les deux attendent.

## Recommandation

`valider`. **Vérifié** : le gain, vingt-quatre lots sur vingt-quatre au-dessus de zéro ; la vérification complète passe dans une copie jetable, avec ces valeurs, et son arbre est celui du candidat mesuré. **Supposé** : que le gain tienne en partie longue, ce que le contrôle dira ; j'en attends +8, de 0 à +15, sans grande confiance. Les lots diffèrent entre eux plus que le hasard ne l'explique : le gain est sûr, son chiffre exact moins.

## Réponses possibles

- `valider` — les tests nommés changent de valeur, et le réglage entre, sauf si son contrôle à 60 s + 0,6 s montre une perte
- `refuser` — le réglage n'entre pas, et le verdict s'inscrit comme une borne
- `contexte-insuffisant` — la demande me revient, et je la réécris en une demande qui la remplace
