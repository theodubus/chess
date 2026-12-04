<!-- socle: couche=demandes zone=publique -->
# D-0061 — Autoriser la révocation du candidat du sondage Syzygy à retirer les 21 tests que ce candidat avait ajoutés

> date : 2026-12-04

## Décision demandée

Autoriser le commit qui révoque le candidat du sondage Syzygy à retirer,
avec le code qu'ils éprouvent, les 21 tests que ce candidat avait
ajoutés, et qu'aucune version de `main` n'a jamais portés.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust, que Théo veut le
plus fort possible ; chaque changement de sa recherche se mesure en match
contre le moteur d'avant, et sa force absolue contre des moteurs classés.

**Le chantier.** Le 1er décembre 2026, Théo a décidé de tester le sondage
des tables de finales Syzygy : lire, pendant la recherche, le résultat
exact des positions à cinq pièces ou moins, dans des fichiers que la
bibliothèque `shakmaty-syzygy` sait lire. Le 4 décembre au matin, il a
validé qu'un gain lu dans les tables s'annonce en centièmes de pion,
vers +298 pions, plutôt qu'en un mat qui n'existe pas. Le code qui relie
le moteur à cette bibliothèque est dans `main` depuis ce matin-là. Le
sondage lui-même, l'agent (l'IA qui travaille sur le dépôt) l'a écrit et
testé ; un second agent, qui n'avait pas la conversation, l'a relu ; la CI
(les contrôles automatiques de GitHub) est verte sous Linux, Windows et
les deux Mac, pull request #360. Reste à mesurer s'il rapporte : le même
commit joué contre lui-même, avec et sans tables.

**La question.** La règle du projet veut qu'un changement de recherche se
mesure sur un commit « fusionné puis révoqué aussitôt » : le candidat
entre dans l'historique de `main`, et le commit suivant l'annule, si bien
que le moteur de `main` ne change pas avant le verdict, quand le candidat
reste dans l'historique pour que le match le construise. Cette
révocation retire le code du sondage, et avec lui ses 21 tests. La
politique du dépôt réserve à Théo toute suppression de test, et le
contrôle du socle qui la garde (`tests.attendus`) juge chaque push comme
la CI le jugera : la révocation ne peut pas partir sans sa validation.

**Pourquoi maintenant, et la prochaine fois.** Les candidats précédents,
deux réseaux de neurones essayés le 28 novembre, partaient avec leur
révocation dans un même push : le contrôle ne voyait aucun test supprimé,
mais la CI ne jugeait jamais le candidat seul, et le 30 novembre deux
tests d'un outil, que le candidat cassait, ne se sont vus qu'après coup.
Celui-ci est parti seul d'abord, pour que la CI le vérifie, et elle l'a
fait. **Chaque futur candidat poussé seul qui ajoute des tests posera la
même question** : l'agent consigne cette friction dans les retours au
socle (l'outillage de mémoire et de contrôle du dépôt), où une règle
durable peut se décider ; cette demande ne porte que sur ces 21 tests.

**Ce que la révocation annule, et ce qu'elle laisse.** Elle applique à
l'envers la rustine de l'attic (le dossier où le projet garde le code
mesuré), qui porte les trois commits de code du candidat : le moteur,
ses tests, trois invariants de `AGENTS.md` et une ligne de `README.md`
reviennent exactement à `main`. Elle laisse l'entrée de la mémoire et un
commit à part de `AGENTS.md` : les lignes de deux workflows de mesure,
ramenées à leur règle et à un renvoi vers `tools/README.md`, qui porte
déjà leur détail ; la place libérée recevait les invariants. Au verdict,
si le match ne refuse pas le sondage, la révocation se révoque et tout
revient tel quel ; sinon elle reste, et les tests ne vivent plus que dans
la rustine. Rien d'autre à faire dans les deux cas.

**La troisième assertion** de `le_seuil_de_mat_est_une_borne_stricte`, qui
affirme qu'un score interne de 29 001 s'annonce en mat, revient à son
état d'avant le candidat. La validation du 4 décembre nomme ce test : le
contrôle l'a accepté en le disant, et n'a refusé que les 21 tests.

Les 21 tests, par fichier :

- `engine/src/search.rs` : `une_prise_vers_un_gain_de_table_se_joue_au_score_de_table`,
  `une_racine_gagnante_rend_le_coup_de_table_sans_chercher`,
  `une_racine_nulle_ou_perdue_se_cherche`,
  `le_coup_de_table_attend_stop_et_ponderhit`,
  `le_controle_de_la_racine_rapporte_le_coup_qu_il_impose`,
  `un_verdict_de_table_coupe_et_se_range_plus_profond`,
  `un_noeud_pv_garde_le_verdict_de_table_pour_borne`,
  `la_futilite_inverse_ne_passe_pas_le_plafond_d_une_perte`,
  `le_plancher_d_un_gain_ne_laisse_chercher_que_le_mat`,
  `la_table_ne_se_sonde_que_dans_ses_conditions`,
  `deux_recherches_avec_tables_rendent_les_memes_noeuds`,
  `deux_fils_avec_tables_rendent_un_coup_legal_et_s_arretent`,
  `les_auxiliaires_partagent_les_tables_et_leurs_sondages` ;
- `engine/src/syzygy.rs` : `la_racine_rend_le_coup_et_le_verdict_qu_il_tient`,
  `le_controle_de_la_racine_ne_lache_jamais_ce_qu_elle_tient`,
  `une_erreur_de_chargement_se_dit_avec_son_dossier` ;
- `engine/src/uci.rs` : `syzygypath_est_annonce_vide_avant_uciok`,
  `les_tables_se_chargent_ou_se_refusent_avec_leur_raison`,
  `syzygypath_branche_les_tables_et_un_refus_ne_change_rien`,
  `tbhits_n_apparait_qu_avec_des_tables` ;
- `engine/tests/uci.rs` : `syzygypath_de_bout_en_bout`.

## Éléments cités

L'empreinte après `@` désigne la version lue.

- ADR-0047@60cc8394 — la décision de l'agent qui spécifie le sondage, dont la mesure sur un commit fusionné puis révoqué (point 8).
- D-0060@e499aeeb — la validation de Théo, le 4 décembre, de l'annonce en centièmes d'un gain de table.
- B-0058@43b34979 — le besoin « sonder les tables de finale Syzygy », que Théo a décidé de tester.
- T-0043@c6446be1 — la tâche du match qui mesurera le candidat et rendra le verdict.
- J-2026-12-04-Q@b82ec840 — l'entrée du journal qui dit ce que livre le candidat, ses tests et ses mesures sans tables.
- J-2026-12-04-R@0a465ce7 — l'entrée du journal qui dit sa revue sans contexte et son balayage de mutation.
- `18d13ba` — le commit candidat, la tête de la pull request #360, CI verte sur lui.

## Où regarder

- [La pull request #360](https://github.com/theodubus/chess/pull/360) : le candidat, ses commits et sa CI.
- [La rustine de l'attic](https://github.com/theodubus/chess/blob/18d13bacf09b910633c6448bf8fa27d01505f53a/tools/attic/t0040-sondage-syzygy.patch) : le contenu complet du candidat, tests compris, que la révocation applique à l'envers.
- [`AGENTS.md`](https://github.com/theodubus/chess/blob/18d13bacf09b910633c6448bf8fa27d01505f53a/AGENTS.md), « Pièges de mesure », la ligne « Un changement de recherche se mesure sur un commit RÉVOQUÉ aussitôt » : la règle qui demande la révocation.

## Options

- **Valider** : la révocation part, puis #360 se fusionne par un commit
  de fusion (`merge`) et non par écrasement (`squash`), qui ferait
  disparaître le candidat de l'historique. `main` ne change pas en net,
  hors des deux lignes de `AGENTS.md` dites plus haut. Le prochain
  travail, donner les tables au seul candidat dans le workflow qui joue
  les matchs (`match.yml`), part de `main`. Effort : aucun. Risque : aucun
  sur le moteur qui joue. Réversible : la révocation de la révocation.
- **Fusionner sans révoquer** : le sondage entre dans `main` avant son
  verdict. Sans tables, le moteur qui joue ne change pas ; mais le banc de
  force contre les moteurs classés (`classes.yml`) donne les tables à tout
  moteur qui annonce l'option `SyzygyPath`, et une série de matchs d'après
  ne se comparerait plus à une d'avant sans le dire. Si le match refuse
  le sondage, le retirer demandera la même validation. Effort : aucun.
  Réversible.
- **Refuser** : #360 reste ouverte jusqu'au verdict, le match se lançant
  depuis sa branche, ce que `match.yml` permet. Le travail suivant s'y
  ajoute, le projet n'ayant qu'une pull request ouverte à la fois : une
  pull request qui grossit, et `main` sans ce travail ni sa mémoire
  jusqu'au verdict. Réversible.

## Conséquences

- **Si Théo valide** : l'agent consigne sa réponse, commite la révocation,
  attend la CI, fusionne #360.
- **S'il choisit de fusionner sans révoquer** : l'agent fusionne #360 tel
  quel et le dit au journal ; la règle reste pour les autres changements.
- **S'il refuse**, ou **sans réponse** : #360 reste ouverte ; les sessions
  suivantes continuent sur sa branche, et le match se lance sur
  `18d13ba`.

## Recommandation

Valider. **Vérifié** : aucun des 21 tests n'existe sur `main` (`git grep`
sur chacun) ; la rustine appliquée à l'envers rend `engine/` et
`README.md` identiques à `main`, et `AGENTS.md` hors des deux lignes
dites ; le contrôle a refusé la révocation sur ces 21 tests, sur eux
seuls. **Supposé** : que le match tranche sans surprise de procédure — un
workflow qui refuse, des runners qui manquent —, ce que T-0043 dira.

## Réponses possibles

- `valider` — la révocation retire les 21 tests nommés ; #360 se fusionne en `merge`.
- `fusionner-sans-revoquer` — #360 se fusionne sans révocation ; le sondage entre dans `main` avant son verdict.
- `refuser` — #360 reste ouverte jusqu'au verdict du match.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
