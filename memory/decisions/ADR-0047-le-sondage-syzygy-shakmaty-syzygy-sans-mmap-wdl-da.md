<!-- socle: couche=decisions zone=publique -->
# ADR-0047 — Le sondage Syzygy : shakmaty-syzygy sans mmap, WDL dans la recherche après une remise à zéro, DTZ à la racine, les scores de table entre l'évaluation et les mats

> statut : acceptée · date : 2026-12-04 · ref : B-0058@8720f6dd, D-0050@97e52cef, B-0092@5b89e91c, J-2026-12-04-I@144ffa25, J-2026-12-01-U@6e2cb743, ADR-0007@a83563c3, ADR-0008@44470508, ADR-0028@675f2827, ADR-0036@4ed19145, ADR-0039@7e068c39, F-0010@2329cbc3, F-0011@65aae671, F-0016@a348b13e, T-0038@5edebc76 · lu : decisions@4199d3f4

## Contexte

Théo a décidé de tester le sondage des tables de finales (D-0050) ; il est
pertinent depuis que `.github/workflows/classes.yml` donne les tables à
3, 4 et 5 pièces aux moteurs qui déclarent `SyzygyPath`, comme la CCRL,
et exige d'eux un `tbhits` non nul à l'essai (B-0092). L'effet attendu
est petit : +2,7 Elo chez Stockfish 15 au réseau, à six pièces, de
source secondaire ; Texel, au banc, sans effet mesurable des tables
(J-2026-12-01-U). Le code doit coûter peu et ne rien changer au moteur
qui joue sans tables. Ce qui a été lu et éprouvé : J-2026-12-04-I.

## Décision

1. **`shakmaty-syzygy` 0.28.1**, avec `shakmaty` 0.30, GPL-3.0-or-later,
   la combinaison qu'ADR-0007 prévoyait. API sûre : lecture par `read_at`
   ou `seek_read`, erreurs en valeurs, une table manquante ne panique
   pas, `Tablebase` partagé entre fils ; aucun `unsafe` dans notre code.
   **Écartés** : `pyrrhic-rs` (du C transcrit, état global, une instance
   par processus, `mmap` qui panique) ; Fathom par FFI, qui demanderait
   de l'`unsafe` (ADR-0039) et un compilateur C partout ; un sondeur à
   nous, pour aucune vitesse à gagner (l'argument d'ADR-0008). **Sans
   `mmap`** : `with_mmap_filesystem` est une `unsafe fn`, et un fichier
   tronqué lèverait `SIGBUS`. Si les appels système pèsent, la réponse
   est une profondeur minimale de sondage.
2. **Le passage du plateau**, par les bitboards, jamais par une FEN :
   `Board::try_from_bitboards`, un `Setup` (trait, prise en passant,
   horloge, aucun droit de roque) et `Chess::from_setup`. Une conversion
   refusée vaut « pas de résultat ».
3. **Où l'on sonde.**
   - **Dans la recherche**, dans `search_node`, hors racine et hors
     recherche singulière, à profondeur restante ≥ 1, après la coupure
     par la table de transposition et avant l'évaluation statique ; avec
     des tables chargées, au plus `max_pieces()` pièces, l'horloge des
     cinquante coups à zéro et aucun droit de roque. À l'horloge nulle,
     juste après une prise ou un coup de pion, le WDL (gain, nulle,
     perte) de la table est exact sous la règle des cinquante coups, ce
     que suppose `probe_wdl_after_zeroing`. WDL seul ; un sondage en
     échec ne rend rien, la recherche continue.
   - **Pas en quiescence** : le nœud qui la précède a sondé après la
     prise, et ses nœuds sont les plus nombreux. La mesure du mécanisme
     dira s'il faut y revenir.
   - **À la racine** dans les tables : un gain, maudit ou non (*cursed
     win*, que la règle des cinquante coups peut annuler), se joue par
     `best_move`, optimal en DTZ (la distance à la remise à zéro), sans
     recherche : tous les coups gagnants valant le même score de table,
     la recherche pourrait tourner en rond jusqu'à la nulle. Une nulle ou
     une perte se cherchent, puis le coup trouvé est confronté à la
     table, et `best_move` le remplace s'il perd ce que la racine tient :
     la recherche garde ses chances pratiques, la table lui interdit de
     perdre la nulle. La boucle de la racine ne change pas ; le coup de
     table sort par la même porte, et `go infinite` comme le ponder
     attendent comme aujourd'hui. Jamais de coupure à la racine.
4. **Le score sondé.** Gain `TB_WIN - ply`, borne basse ; perte
   `-(TB_WIN - ply)`, borne haute ; nulle `DRAW`, gain maudit `DRAW + 1`
   et perte bénie `DRAW - 1`, exactes — des nulles que l'adversaire peut
   encore gâcher. Stocké sans coup à la profondeur `depth + 6` bornée par
   `MAX_DEPTH`, pour survivre aux remplacements sans figer la table ; le
   bonus est un réglage ouvert qui entre dans F-0010 avec le code.
   Coupure comme une entrée de la table, sinon la recherche continue.
   - **`TB_WIN = MATE - MAX_PLY - 1`**, 29 871 : de 29 743 à 29 871,
     au-dessus de `MATE_THRESHOLD` et de toute évaluation, sous tout mat
     trouvé en moins de `MAX_PLY` plis. Ce qui traite un score au-delà du
     seuil en résultat forcé s'y applique tel quel : `score_to_tt` le
     normalise du ply (une distance à l'entrée dans la table, comme un
     mat une distance au mat), la fenêtre par distance au mat reste
     au-dessus, le coup nul rend bêta, l'aspiration ne parie pas autour,
     les élagages l'excluent, `iterate` s'y arrête. Aucune borne de
     l'évaluation ne bouge.
   - **L'annonce** : `Score::from_internal` rend `Mate` au-delà de
     `TB_WIN` seulement, `Cp(score)` en deçà ; un gain de table s'affiche
     vers +298 pions, pas en un mat en soixante coups qui n'existe pas.
     Cela change la troisième assertion de
     `le_seuil_de_mat_est_une_borne_stricte` : une demande à Théo, que la
     tâche de la recherche attend. **Écartées** : sous `MATE_THRESHOLD`,
     les scores de table chevaucheraient l'évaluation et échapperaient aux
     gardes des résultats forcés, celle du coup nul d'abord ; abaisser la
     borne de l'évaluation changerait plusieurs valeurs attendues du
     réseau.
5. **L'option UCI** `option name SyzygyPath type string default
   <empty>`, découpée par `std::env::split_paths` ; vide ou `<empty>`,
   plus de tables. Un dossier sans table ou une erreur : `info string`,
   et les tables d'avant restent, comme pour `EvalFile`. **Déclarée sur
   toutes les cibles**, l'annonce que compare `pages.yml` restant celle
   du binaire ; hors Unix et Windows (le WASI de la version web), où
   `Tablebase::new` n'existe pas, elle répond que les tables n'y sont
   pas prises en charge : le seul `cfg` que la dépendance impose. Un
   système de fichiers portable partout coûterait au moteur natif, pour
   une version web sans fichiers (ADR-0028). **`tbhits N`** dans les
   lignes `info`, seulement avec des tables chargées.
6. **Fils et déterminisme.** Un `Arc<Tablebase<Chess>>` partagé, posé
   comme le réseau ; `tbhits` sommé comme les nœuds. Un sondage ne dépend
   que de la position et des tables : à un fil, la recherche reste
   déterministe au nœud près. Sans tables, l'arbre ne bouge pas :
   `bench` reste à 85 436 nœuds, l'empreinte des quatre systèmes aussi.
7. **Les tables des tests** : les dix fichiers à trois pièces (KPvK,
   KNvK, KBvK, KRvK, KQvK, WDL et DTZ, 26 400 octets), dans un dossier
   `syzygy` sous `engine/tests/`, **ceux que la CI vérifie** : du miroir
   que lit `classes.yml`, confrontés par `tbcheck` aux listes de
   `syzygy1/tb` (`0bb8aee`). Un test confronte la somme que chacun porte
   en queue à celle de la liste. Le proxy de la session refusant le
   miroir, ils entrent une fois, par une ouverture de l'environnement que
   Théo approuve, ou par l'artefact d'un job ; pas depuis python-chess,
   dont six fichiers sur dix diffèrent. Quatre et cinq pièces se
   vérifient sur un runner, par la sonde de `classes.yml`.
8. **La mesure**, dans cet ordre : le code sans tables, `bench` au nœud
   près puis `tools/timing.sh` sans ralentissement (ADR-0036) ; le
   mécanisme en vraies parties à `8+0,08` — la part de parties qui
   entrent dans les tables après une remise à zéro, les sondages par
   recherche, leur coût, ce qu'ils bornent de l'effet ; l'effet, le même
   commit avec les tables contre lui-même sans, notre jumeau, par
   `match.yml` qui reçoit la chaîne des tables de `classes.yml`, à
   `8+0,08`, quatre jobs à longueur fixe mis en commun (± 3,1 à 4,0,
   F-0016), avec le critère écrit avant : fusion sauf si la borne haute
   est sous zéro. Le commit mesuré est fusionné puis révoqué aussitôt.

## Conséquences

- Les tâches de B-0058 : les tables des tests et le pont vers la
  bibliothèque ; la recherche, la racine et UCI, après la réponse de
  Théo ; la chaîne des tables dans `match.yml` ; le mécanisme ; le match.
- Une dizaine de dépendances de plus, que `ui/wasm` compile aussi.
- **Fusionné, notre moteur reçoit les tables de `classes.yml`** : une
  série d'après ne se compare pas à une d'avant sans le dire (F-0011).
- **Se défaire** : retirer le module, l'option, les lignes de la
  recherche et la dépendance ; sans tables, rien d'autre ne suit.
