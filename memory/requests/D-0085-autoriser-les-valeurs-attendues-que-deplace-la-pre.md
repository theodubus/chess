<!-- socle: couche=demandes zone=publique -->
# D-0085 — Autoriser les valeurs attendues que déplace la première couche dense en i16 à × 512 (L-0046)

> date : 2026-12-17

## Décision demandée

Autoriser le changement des valeurs attendues de deux tests de `engine/src/nnue.rs`, `un_reseau_multicouche_a_la_taille_que_bullet_ecrit` et `le_produit_creux_lit_chaque_colonne_et_tient_les_extremes`, que déplace le passage de la première couche dense des réseaux à couches de `i8` × 64 à `i16` × 512.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust que tu développes pour le rendre aussi fort que possible ; son évaluation est un réseau de neurones (NNUE) entraîné sur ta carte graphique par la bibliothèque bullet, et l'agent en mène le code et les mesures.

**Le chantier.** Ajouter au réseau qui joue (N10r16h512 : 16 « seaux de roi », des jeux de poids choisis selon la case du roi, et 512 neurones d'entrée) deux petites couches denses, de 16 puis 32 neurones ; le même réseau avec ces couches s'appelle n10r16h512l. Ce que ces couches rapporteront en force n'est pas connu : seul un match le dira. Ta séance du 16 au 17 déc. l'a entraîné pendant vingt heures ; le contrôle final de l'entraîneur l'a refusé ce matin, parce que le moteur ne l'évaluait pas comme bullet sur dix-huit positions de contrôle (écart maximal 79 centièmes de pion pour 50 admis, dans les tables que tu m'as collées le 17 déc.). Le diagnostic, fait cet après-midi sur les poids que tu as poussés sur une branche jetable, innocente le moteur : la cause est l'arrondi de la première couche dense, stockée en entiers de 8 bits à l'échelle 64 comme dans l'exemple de bullet à couches denses, un pas aussi gros que les poids eux-mêmes. L'agent a décidé de la stocker en entiers de 16 bits à l'échelle 512, et de requantifier le réseau depuis ses poids flottants, sans réentraîner. Mesuré sur 2 494 positions de parties, l'écart maximal au calcul flottant vaut 98 à l'échelle 64, 51 à 256, **45 à 512** (aucune position au-delà de 50), 40 à 1 024 ; le plancher, que laisse la couche d'entrée, est à 36. Au-delà de 512, presque rien de plus.

**La question.** Ce changement de format déplace deux valeurs attendues de tests existants, et la politique du projet interdit à l'agent de les changer sans ton accord, une décision qu'il a écrite lui-même ne suffisant pas. Rien n'est commité ni poussé : le travail est prêt dans un répertoire de travail git séparé, sur le conteneur de la session.

Le détail. Le fichier d'un réseau à couches grossit d'un octet par poids de cette couche (deux au lieu d'un). Le programme d'entraînement passe au même format : les séances suivantes l'écriront directement, sans requantifier. Un fichier à couches écrit à l'ancien format a une autre taille et serait refusé au chargement, jamais mal lu ; il n'en existe qu'un, n10r16h512l refusé, qu'aucun match n'a mesuré et que ce lot requantifie. Les deux tests :

1. `un_reseau_multicouche_a_la_taille_que_bullet_ecrit` affirme la taille du fichier, calculée à la main, pour cinq largeurs H de couche d'entrée (seule la ligne de la largeur du binaire, 512, s'exécute ; les autres servent le jour où elle change). Avec un seau de sortie : 201 344 → 203 392 (128), 400 256 → 404 352 (256), 599 168 → 605 312 (384), **798 080 → 806 272 (512)**, 1 593 728 → 1 610 112 (1 024). Avec quatre seaux de roi et huit de sortie (des jeux de poids choisis selon le nombre de pièces) : 822 080 → 838 464, 1 625 152 → 1 657 920, 2 428 224 → 2 477 376, **3 231 296 → 3 296 832**, 6 443 584 → 6 574 656. La formule de son commentaire passe de 6 274·H + 18 976 à 6 402·H + 18 976 octets (18 976 : 8 seaux × 593 flottants × 4 octets).
2. `le_produit_creux_lit_chaque_colonne_et_tient_les_extremes` (le « produit creux » calcule la première couche en sautant les entrées nulles ; il est en test, pas encore en jeu) met tous les poids à leur extrême pour vérifier que la somme ne déborde pas : −128 et +127 (les bornes d'un `i8`) deviennent −1 024 et +1 024, la borne que le moteur admet désormais au chargement. Pourquoi elle : une entrée de la couche vaut au plus 255² = 65 025, et 32 de ces produits par un poids de 1 024 tiennent tout juste dans un entier de 32 bits, d'où des sommes par tranches de 32 ; bullet écrit au plus 1 014. La somme attendue reste la même formule, 512 × 65 025 × le poids.

Changent aussi, sans être des valeurs attendues : l'endroit du fichier où `un_poids_dense_qui_n_est_pas_un_nombre_est_refuse` écrit son flottant invalide (le refus attendu ne change pas), le calcul de référence en flottants auquel les tests comparent le moteur (qui relit la couche en `i16`), le générateur de réseaux aléatoires des tests, et la taille de n10r16h512l attendue par le script de ta dernière séance, `tools/seance-c5.sh` (12 668 480 → 12 734 016 octets). S'ajoutent deux tests neufs : le refus d'un poids au-delà de ±1 024, et la confrontation de n10r16h512l requantifié aux valeurs de l'entraîneur sur les dix-huit positions de ta table du 17 déc. : écart médian 3, maximal 19 centièmes, sous le critère de 15 et 50, quand l'ancien format y donnait 8 et 79 ; sur le code d'avant, ce test échoue, le fichier n'ayant pas la taille attendue. Le nouveau fichier vient d'un script Python sans dépendance, versé au dépôt avec le lot, qui vérifie d'abord que ses deux sources, les poids flottants et l'ancien fichier, sont le même réseau.

## Éléments cités

- ADR-0048@4cc50181 — la décision de l'agent, du 17 déc. : la première couche dense en `i16` à × 512, et n10r16h512l requantifié depuis ses poids flottants.
- J-2026-12-17-K@bfaeb3c8 — la mesure, couche par couche, qui nomme la cause du refus et compare cinq échelles sur 2 494 positions de parties.
- J-2026-12-17-J@8971acf1 — tes deux tables de confrontation du 17 déc., dont la colonne de l'entraîneur sert au test neuf.
- L-0046@6b49569e — le lot qui porte ce changement, avec ses fichiers et sa revue.
- T-0078@483c7c55 — la tâche du diagnostic, dont ce changement est la dernière case.

## Où regarder

- [ADR-0048](https://github.com/theodubus/chess/blob/b01b8109bab892976f83e09afaf71171a95f4f28/memory/decisions/ADR-0048-la-premiere-couche-dense-d-un-reseau-multicouche-s.md) — vérifier le choix de × 512 contre × 256, × 1 024 et le réentraînement, et la borne qui empêche le débordement.
- [J-2026-12-17-K](https://github.com/theodubus/chess/blob/b01b8109bab892976f83e09afaf71171a95f4f28/memory/journal/2026-12-12.md#j-2026-12-17-k--t-0078--l%C3%A9cart-de-n10r16h512l-est-la-quantification-de-la-premi%C3%A8re-couche-dense-%C3%A0--64-pas-linf%C3%A9rence-du-moteur--d%C3%A9compos%C3%A9-couche-par-couche) — vérifier le tableau des écarts par échelle, d'où vient la décision.

## Options

- **Valider** : le lot L-0046 se commite tel qu'éprouvé, avec ces deux tests changés, se fait relire par un relecteur sans contexte, puis entre dans la pull request de la session. Effort : faible, le code est écrit et vérifié. Risque : faible ; le réseau qui joue n'a pas de couches denses, ni le banc (six positions cherchées à profondeur fixe, dont le nombre de nœuds sert d'empreinte de la recherche) ni le jeu ne bougent, et le nouveau format est confronté à l'entraîneur sur un vrai réseau. Réversible : un commit à révoquer.
- **Refuser** : les tests et le format restent ; n10r16h512l ne se mesure pas, et un réseau à couches devrait être réentraîné autrement (vingt heures de ta carte, ses poids bornés à ±0,99 pour tenir dans un `i8` à l'échelle 128, comme l'exemple avancé de bullet), ou l'axe des couches s'arrête. Effort nul, réversible.

## Conséquences

- Si tu valides : L-0046 entre ; puis la vitesse de n10r16h512l se mesure en rejouant des parties enregistrées, le produit creux compris ; puis l'échelle de ses marges d'élagage (sa « sonde des marges ») ; puis son match contre le réseau qui joue, dont l'attendu tiendra compte de son coût en vitesse. S'il gagne, il s'embarque comme chaque réseau gagnant, sans autre demande.
- Si tu refuses : le réseau à couches attend une autre voie ; le reste du travail continue.
- Sans réponse : rien de L-0046 n'est commité ; l'agent avance sur la génération de données d'entraînement en cours et sur un match qui compare deux recettes d'entraînement.

## Recommandation

Valider. Vérifié : dans la copie à part, `tools/verify.sh`, la vérification complète du dépôt, passe avec ces changements ; le test neuf passe sur le nouveau code et échoue sur l'ancien ; le script de requantification refuse des fichiers tronqués ou modifiés d'un octet, et retrouve exactement les poids `i8` d'avant depuis les flottants. Supposé : que le passage de 8 à 16 bits ne coûte pas de temps notable au moteur — il se mesurera avant tout match ; un coût notable se déduirait de l'attendu du match, sans revenir sur le format.

## Réponses possibles

- `valider` — les deux tests nommés changent comme décrit, et L-0046 se commite.
- `refuser` — rien ne change ; le réseau à couches attend une autre voie.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
