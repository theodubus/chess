<!-- socle: couche=demandes zone=publique -->
# D-0059 — L'ordre des jalons : JA-0003, JA-0008 réduit au banc, JA-0004 (B-0096 y passant), JA-0009 en parallèle, JA-0005

> date : 2026-12-03

## Décision demandée

Valider l'ordre des jalons ouverts — les réglages du réseau clos, puis le banc de mesure vérifié, puis le prochain réseau (avec sa série de force), le rejugement des rustines en parallèle, la cadence longue en dernier — et les trois changements du backlog qui l'écrivent, dont un qui fait attendre le prochain réseau le temps du banc.

## Contexte

**Le projet.** ShallowRed, un moteur d'échecs en Rust que Théo développe avec l'agent : un réseau de neurones (NNUE) évalue les positions, la recherche les explore, et chaque changement se mesure en matchs contre la version d'avant, joués sur les machines de GitHub (les runners).

**Le chantier.** Le travail se range dans un backlog : des besoins (ce qu'il faut obtenir), découpés en tâches (ce que l'agent fait), groupés en jalons (un but), chacun avec ses cases « Fait quand » à cocher. Le 2 décembre, Théo a voulu que le banc de mesure de force absolue — les moteurs classés par la liste CCRL contre lesquels le nôtre joue — soit vérifié avant d'embarquer le prochain réseau (le faire jouer à la place de l'actuel), « en parallèle » du travail sur ce réseau ; et il a créé un jalon pour rejuger les rustines écartées. Le 3 décembre, il a sorti du jalon des réglages un besoin de la prochaine campagne de réglage, laissant ce jalon prêt à se clore.

**La question.** La feuille de route — l'ordre que l'outillage du dépôt (le socle) calcule pour le backlog — mettait le prochain réseau avant le banc, et Théo a demandé un ordre recommandé à valider. Le socle n'ordonne deux jalons que si l'un attend l'autre (`après`), et cette attente bloque : les tâches du jalon qui attend ne se prennent pas avant. Ce que rien n'ordonne, le numéro du jalon le tranche.

**Les cinq jalons.** JA-0003, les réglages du moteur suivent le réseau : fait, il se clôt dès que les besoins mis de côté (la réserve) auront été relus. JA-0004, le prochain réseau : son architecture (seize seaux de roi, couches cachées) et ses données, au rythme des séances d'entraînement sur la carte graphique de Théo ; aucune de ses tâches n'est encore découpée. JA-0005, ce qui ne se voit qu'aux parties longues. JA-0008, le banc vérifié : la vitesse des adversaires, qu'un adversaire construit plus lent que son binaire officiel ne joue pas sous sa note (B-0095 : sa tâche T-0034 est prête, T-0035 suit, soit une à deux sessions et quelques heures de runners) ; le livre d'ouvertures équilibré (B-0093, fait) ; puis la série de force du prochain réseau sur ce banc (B-0096). JA-0009 : les ~99 rustines écartées — des changements essayés puis rejetés, gardés dans le dossier `tools/attic/` — rejugées sur le moteur d'aujourd'hui, des jours de runners.

**L'obstacle.** B-0096 ne se joue qu'après l'embarquement d'un réseau, que produit JA-0004. Si JA-0004 attendait JA-0008 avec B-0096 dedans, chacun attendrait l'autre, et le socle ne le signalerait pas. D'où B-0096 déplacé dans JA-0004, dont l'embarquement appelle déjà cette série.

## Éléments cités

L'empreinte après `@` désigne la version de l'entrée lue pour écrire cette demande.

- JA-0003@c8d71ac7 — le jalon des réglages et de la vitesse, prêt à se clore.
- JA-0004@68905b2e — le jalon de l'architecture et des données du prochain réseau.
- JA-0005@89375bf9 — le jalon de la mesure à cadence longue, après JA-0004.
- JA-0008@7692ddd6 — le jalon du banc de force vérifié contre la liste CCRL.
- JA-0009@f0c524c4 — le jalon qui rejuge les rustines écartées, après JA-0003.
- B-0093@7aaafc88 — le livre public équilibré du banc et son étalonnage, fait le 3 déc.
- B-0095@b5dbcab9 — chaque adversaire du banc aussi rapide que son binaire officiel pour Linux.
- T-0034@c4f7638f — la tâche prête de B-0095 : une mesure de vitesse dans `classes.yml`.
- T-0035@46306afe — la tâche suivante de B-0095 : les huit adversaires mesurés, les trop lents reconstruits.
- B-0096@ccfe2655 — la série de force du prochain réseau, jouée sur le banc vérifié.
- B-0097@0a7f9f03 — le besoin de JA-0009 : classer et rejuger les rustines de l'attic.
- D-0054@171cf669 — la décision du 2 déc. : le banc vérifié avant l'embarquement, en parallèle de JA-0004.
- D-0055@30666736 — la décision du 2 déc. qui crée JA-0009, après JA-0003.
- D-0058@75918589 — la décision du 3 déc. qui sort B-0100 de JA-0003.
- B-0100@ae2781fd — la marge d'un test de l'extension négative, en réserve jusqu'à la prochaine campagne de réglage.

## Où regarder

- [JA-0008](https://github.com/theodubus/chess/blob/0189e143bbbe4297db34efa150c16e9f108b832c/memory/backlog/JA-0008-le-moteur-est-situe-sur-un-banc-verifie-contre-la.md) : son « Fait quand » perdrait sa seconde case, la série du réseau suivant.
- [JA-0004](https://github.com/theodubus/chess/blob/0189e143bbbe4297db34efa150c16e9f108b832c/memory/backlog/JA-0004-l-architecture-et-les-donnees-suivantes.md) : il gagnerait B-0096 et cette case, et attendrait JA-0008.
- [JA-0005](https://github.com/theodubus/chess/blob/0189e143bbbe4297db34efa150c16e9f108b832c/memory/backlog/JA-0005-le-moteur-est-mesure-a-cadence-longue.md) : il attendrait aussi JA-0009.
- [.socle/retours.md](https://github.com/theodubus/chess/blob/0189e143bbbe4297db34efa150c16e9f108b832c/.socle/retours.md), constat n° 6 : le socle n'a pas d'ordre qui ne bloque pas.

## Options

- **L'ordre recommandé, en suite** — 3 → 8 → 4 → 9 → 5. Trois changements : B-0096 et sa case passent de JA-0008 à JA-0004 ; JA-0004 attend JA-0008 ; JA-0005 attend aussi JA-0009, sans quoi il passerait avant lui par son numéro une fois JA-0004 clos. JA-0009 n'attend déjà que JA-0003 : il passe après JA-0004 par son numéro, sans l'attendre, et ses matchs prennent les runners que JA-0004 laisse libres. Effort : quelques lignes. Risque : **c'est revenir sur le « en parallèle » du 2 décembre** le temps du banc — une à deux sessions pendant lesquelles rien de JA-0004 ne se prépare ; comme aucune de ses tâches n'est découpée, le retard réel est celui du découpage. Réversible : des `après` se récrivent.
- **En parallèle, comme le 2 décembre** — JA-0004 n'attend pas JA-0008 ; la tâche qui embarquera le prochain réseau attendra B-0095 quand elle sera découpée, ce qui tient la décision au plus près. La feuille de route garde l'ordre des numéros (3, 4, 5, 8, 9) : faux à l'affichage, mais sans effet tant que JA-0004 n'a pas de tâche prête. Effort : aucun maintenant. Risque : un ordre affiché que personne n'a choisi. Réversible.
- **JA-0009 avant JA-0004** — l'ordre en suite, et JA-0004 attend aussi JA-0009 : affichage 3, 8, 9, 4, 5. Risque : le prochain réseau attend des jours de runners de rejugement. Réversible.

## Conséquences

Si Théo valide : l'agent écrit les trois changements dans un commit qui cite cette demande, et la feuille de route montre 3, 8, 4, 9, 5. S'il répond `en-parallele` : rien ne change dans les jalons, et l'attente sur B-0095 s'écrira sur la tâche d'embarquement. S'il refuse : rien ne change, et l'agent attend l'ordre qu'il donne. Sans réponse : rien ne change ; l'agent mène T-0034, qui vient d'abord dans tous les cas.

## Recommandation

L'ordre en suite. Vérifié : JA-0003 a ses deux cases cochées (D-0058) ; B-0093 est fait et seul B-0095 reste au banc ; B-0096 ne peut précéder un embarquement ; le socle refuse une priorité sur un jalon et départage par numéro ce que `après` ne tranche pas (lu dans son code). Supposé : que le banc ne prenne qu'une à deux sessions ; que le prochain réseau soit le plus gros levier de force ; que le rejugement remplisse les temps morts des runners sans retarder JA-0004.

## Réponses possibles

- `valider` — l'ordre en suite et ses trois changements sont écrits ; JA-0004 attend le banc.
- `en-parallele` — aucun jalon n'attend l'autre ; la tâche d'embarquement attendra B-0095.
- `jalon-9-avant-4` — l'ordre en suite, et JA-0004 attend aussi JA-0009.
- `refuser` — rien ne change ; l'agent attend l'ordre que Théo donne.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
