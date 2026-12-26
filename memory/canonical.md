<!-- socle: couche=canonique zone=publique -->
# Mémoire canonique

L'état vérifié du projet : un fait par entrée, avec son statut et sa preuve.
Un fait ne change qu'avec une référence de preuve nouvelle ; réfuté, il est
barré et conservé. Lue à chaque session : elle reste sous son budget, et ce
qui n'a plus à être lu à chaque fois s'archive dans le journal.

## F-0005 — Les données d'entraînement gardées par GitHub expirent du 24 déc. 2026 au 18 mars 2027

> statut : mesuré · preuve : J-2026-11-17-AG, J-2026-11-23-O, J-2026-11-23-Q, J-2026-11-23-R, J-2026-12-11-D, J-2026-12-19-A · source : relevé à l'API de GitHub le 17 nov. 2026, workflow `nnue-datagen.yml` · date : 2026-11-17

Par génération, la date du dernier artefact : la première vague d'A21
le 24 déc. 2026, la vague au réseau du 29 sept. le 28 déc., le n° 13 le
5 janv. 2027, puis le n° 18 le 14 janv., le n° 20 le 18, sa suite le 19,
le n° 21 le 24, le n° 22 le 29, B-0023 du 8 au 11 mars 2027, B-0024
du 15 au 18 mars. Passé ces dates, la machine de Théo porte la seule
copie. La copie de ce qui sert encore : D-0025, B-0077.

## F-0007 — L'évaluation qui joue est le réseau embarqué n10r16h512g, depuis le 24 déc. 2026

> statut : mesuré · preuve : fichier:engine/src/nnue.rs, J-2026-12-24-AX, J-2026-12-25-N · source : son match contre n10r16h512e, `match.yml`, douze jobs · date : 2026-12-24

Le binaire embarque `reseaux/n10r16h512g-768x16hm-512-s8-800.bin`
(constante `EMBEDDED` d'`engine/src/nnue.rs`) : `(768 × 16 → 512) × 2 →
1`, seize seaux de roi en miroir, huit seaux de sortie, appris sur
24,00 G positions étiquetées à 1 250 nœuds (B-0024, B-0023), 800
superlots, à la recette en étapes. Il a battu n10r16h512e, même recette
et 16,81 G positions plus anciennes, de +3,10 ± 2,75 Elo sur 16 800
parties à `8+0,08`, au facteur 2,85. À `60+0,6`, le moteur qui le joue
rend +1,58 ± 7,83 contre `73e0398`, pour +18,3 à `8+0,08` : gain non démontré (J-2026-12-25-N, B-0158). L'évaluation faite main reste
(`EvalFile <none>`) : c'est elle qu'évaluent le banc et les tests de
recherche, pas celle qui joue. Ses prédécesseurs : J-2026-12-21-AE,
J-2026-12-11-L, J-2026-11-30-C, J-2026-11-18-CL.

## F-0008 — Le facteur des marges du réseau qui joue vaut 2,85

> statut : mesuré · preuve : fichier:engine/src/search.rs, J-2026-11-17-X, J-2026-11-18-CL, J-2026-11-29-G, J-2026-12-11-L, J-2026-12-21-AE, J-2026-12-24-L, J-2026-12-24-AX · source : `CLAUDE.md`, « Invariants du moteur » et « Décisions structurantes » · date : 2026-12-24

L'aspiration et l'élagage delta passent par `scaled_margin`, multipliés
par `NETWORK_MARGIN_PERCENT` / 100 quand un réseau joue : 285, soit 2,85,
depuis N5l (14 oct. 2026). La futilité et la marge singulière, mesurées au
réseau, passent par `network_margin` ; la futilité inverse ne passe par
aucune des deux. Le facteur appartient au réseau ; son histoire est au
journal (J-2026-12-21-AE). n10r16h512g, sondé à +11,8 % du réseau d'avant
(J-2026-12-24-L), a gagné son match à 2,85 (J-2026-12-24-AX).
La faite main garde ses marges au bit près.

## F-0009 — Les réglages ouverts du réseau : chaque valeur, sa borne mesurée, sa marge, son prochain test

> statut : mesuré · preuve : J-2026-11-18-B, J-2026-11-18-BE, J-2026-11-18-DD, J-2026-11-29-D, J-2026-11-30-C, J-2026-12-11-L, J-2026-12-14-N, J-2026-12-15-R, J-2026-12-18-C, J-2026-12-18-Y, J-2026-12-21-AE, J-2026-12-23-AK, J-2026-12-25-M, J-2026-12-24-AX · source : la section « Les réglages ouverts » de `tools/README.md`, les verdicts du 21 oct. au 25 déc. · date : 2026-12-25

Aucun n'est résolu : une valeur validée est une borne basse (ADR-0032).
Matchs à `8+0,08`, ± à 95 % ; marges estimées, confiance faible sauf (m),
moyenne. L'histoire de chaque mesure : J-2026-11-18-B.

| réglage | valeur | ce qui la borne | marge | ensuite |
|---|---|---|---|---|
| superlots | 800, soit 5,09 passes | 400 → 800 +5,43 ± 3,34, de 13 à 26 passes | +2 à +10 au doublement | 1 600 (B-0028, D-0113) |
| poids du résultat | 0,5, au cosinus | 0,625 −1,86, 0,75 −2,95 (± 3,3) | rien au-dessus (m) | 0,375 ; rouvert si passes ou données changent |
| forme du pas | en étapes, 36, 36, 582, 146 sur 800 (B-0123) | contre le cosinus, +4,59 ± 3,33 à 400 superlots, +11,50 ± 2,23 à 800 | inconnue : proportions jamais variées | aucun test |
| perte | écart au carré | exposant 2,5 +0,84 ± 3,28 | ~0 ± 3 (m) | rouvert si les données changent |
| taille de lot | 16 384 | 8 192 −5,43, 32 768 +2,30 (± 3,3) | 0 à +3 vers les grands | 32 768 avec son pas |
| filtre des positions | ply ≥ 16 | 8 −3,78, 24 −4,37 (± 3,3) | fine (m) | 12 et 20 |
| poids variable | constant | 0,25 → 0,75 −1,99 ± 3,32 | ~0 ± 3 (m) | une autre pente |
| volume | 24,00 G au réseau qui joue | doubler +7,38 ± 3,40 ; × 1,43 à 800 superlots, +1,7 ± 3,9 par différence | inconnue à 5 passes | après B-0028 |
| étiqueteur | 1 250 nœuds, tranches suivantes (B-0024) | 1 250 contre 2 500 +5,46 ± 3,23, 2 500 contre 5 000 +5,77 ± 3,34, 10 000 −7,38, à temps égal ; à volume égal, un étiqueteur ~+40 plus fort +10,15 ± 3,33 à 256 unités, ~+64 +1,36 ± 2,81 à 512 | 0 à +6 | 625 nœuds |
| largeur | 512, qui joue | 384 +24,86, 512 +32,57 contre 256 (± 3,3) | 768 : × 1,098 du temps, 0 à +11 | D-0116 |
| seaux de roi | 16, qui joue | 10 contre 4 : +14,77 ± 3,27 à 256 unités, +9,62 ± 3,22 à 512 ; 16 contre 10 : +2,81 ± 2,20 | 0 à +2 au pas suivant | aucun |
| seaux de sortie | 8, selon le matériel | 1 contre 8 seulement | inconnue | B-0066 |
| couches cachées | aucune | 16x32 : −65,9 ± 4,7 ; compensé +18,7 ± 3,3 | 0 sous 0,85 n/s | B-0140 |
| ouvertures du générateur | 8 à 11 demi-coups au hasard | jamais | inconnue | B-0059 |
| seuil des ouvertures | 1 000 (`OPENING_MAX_SCORE`) | jamais en force ; son taux suit l'étiqueteur, 21 % sous N9w50s800 | inconnue | avec B-0059 ; jamais en cours de tranche |
| adjudication du générateur | gain à 2 000 tenu huit demi-coups (`WIN_ADJ_SCORE`), nulle à 400 demi-coups | N10r16h512 à 1 250 nœuds : 0,16 % des adjugées finies autrement, borne haute 0,36 % ; N0 à 5 000 : 0,50 % (n° 7) | inconnue | à resonder à chaque étiqueteur ou budget neuf |

## F-0010 — Les réglages ouverts de la recherche : chaque valeur, sa borne mesurée, sa marge, son prochain test

> statut : mesuré · preuve : J-2026-12-26-AI, J-2026-12-26-AC, J-2026-12-26-Q, J-2026-12-26-B, J-2026-12-25-BN, J-2026-12-25-U, J-2026-12-25-R, J-2026-12-25-P, J-2026-12-25-A, J-2026-12-24-AP, J-2026-12-24-AL, J-2026-12-24-AB, J-2026-12-24-S, J-2026-12-24-R, J-2026-12-24-J, J-2026-12-24-D, J-2026-12-23-BH, J-2026-12-23-AX, J-2026-12-23-AJ, J-2026-12-22-BE, J-2026-12-22-AP, J-2026-12-12-W, J-2026-12-12-N, J-2026-12-03-B, J-2026-11-23-S, J-2026-11-18-B, J-2026-11-18-H, J-2026-11-18-X, J-2026-11-18-Y, J-2026-11-18-AH, J-2026-11-18-AI, J-2026-11-18-AJ, J-2026-11-18-R, J-2026-11-18-BM, J-2026-11-18-BO, J-2026-12-04-Q · source : `tools/README.md` et les preuves · date : 2026-12-26

Les conventions de F-0009, sauf la cadence nommée. Le facteur des
marges du réseau : F-0008. Les verdicts : au journal.

| réglage | valeur | ce qui la borne | marge | ensuite |
|---|---|---|---|---|
| marges et constantes | le θ de la 2e campagne SPSA, au facteur du réseau | +2,11 ± 1,73 sur le 1er θ, lui +10,15 ± 1,75 ; le 3e θ, +1,26 ± 1,86, non retenu | ~0 à +3 | `SEE_PRUNE_MARGIN` seule ; une campagne ne suit plus le réseau d'office |
| seuil de l'élagage par compte (`LMP_BASE`) | `5 + d²` (θ) | 6 : +22,85 ± 9,88 (C17, H1) ; 12 : +17,24 ± 8,51, H1 non retenu (sept., avant le réseau) ; jusqu'à la profondeur 8 au lieu de 3 : +0,52 ± 2,60 (T-0128) | inconnue | SPSA |
| diviseur de la note de la LMR | 5 699 (θ) | 4 000 −2,57, 9 000 −7,20 ; le décalage ± 2 000 plat (± 3,0) | ~0 à +2 | le diviseur par profondeur, le papillon double, à l'écran ; puis SPSA |
| bonus de la LMR aux nœuds de coupure | 2 plis | contre la base sans bonus, 1 pli +3,29, 2 plis +5,06 ; 3 plis contre 2 −0,09 (± 3,1) | ~0 à +2 | SPSA |
| relâchement de la LMR en variante principale | aucun | quatre formes sans gain démontré, la dernière +1,61 ± 2,23 (C74) | ~0 à +2 | déprioritisé |
| marge singulière (`SINGULAR_MARGIN`) | 4·d (θ), dès la profondeur 8 | 10·d contre rien +10,66 ± 3,43 (C41), 20·d +1,13 ; 5·d contre 10·d +2,69 ± 3,41 (C44) ; livre de 500, N2L | inconnue | SPSA |
| historique de correction | 81 % du poids de Stockfish 17.1 (θ) | × 1,5 −5,96 ± 3,09 ; mi-poids +11,26 contre +14,22 au plein | ~0 à +2 | × 0,75 et × 1,25 ; chaque table retirée ; SPSA |
| coupure triviale | sans bonus jusqu'à la profondeur 4, note de la LMR + 2 050 | +2,90 ± 1,84 (T-0118) ; le groupe +7,84 ± 2,59 | inconnue | 3 et 6 plis |
| gravité de l'historique | plafonds 7 183 et 29 952, bonus `clamp(336·d − 547, 1, 1561)` × 103 % (θ) | bonus × 0,5 −5,03, × 2 +2,48 (± 3,0) | quelques Elo | SPSA avec le diviseur ; papillon contre continuations |
| pendule sans contrôle annoncé (`MOVES_TO_GO_DEFAUT`) | 15 coups, 20 sans incrément, l'incrément entier, dure à 4 budgets, au plus la moitié | contre 12 coups, un demi-incrément, dure à 3 : +5,23 ± 2,50 ; à `12+0`, +21,68 ± 4,82, puis 25 contre 15 +7,32 ± 4,67, 20 contre 25 +4,34 ± 4,41 et +4,28 ± 4,37 | inconnue | 17 sans incrément |
| douces par stabilité du coup (`SOFT_PERMILLE`) | 1 825, 885, 513, 257 ‰ | la règle +7,87 ± 6,08 (C25) ; recalées au réseau, aucun gain à la sonde | ~0 | T-0125 |
| réserve avant un contrôle (`CONTROL_RESERVE_PERCENT`) | 50 % | +2,43 ± 6,01 à `40/8` (C26) ; incrément entier, dure à 4 : +3,27 ± 2,52 à `40/8+0,04` (T-0174) | inconnue | aucun test décidé |
| table (`DEFAULT_SIZE_MB`, seaux) | 64 Mio ; seaux de quatre, la moins utile cède (profondeur − 8 × âge) | la pression de 60+0,6, reproduite à 2 Mio, −19,42 ± 5,78 (C28) ; 16 → 64 Mio +2,90 ± 5,72 (C30) ; les seaux +30,13 ± 5,60 sous cette pression, +1,85 ± 5,51 au défaut (C29) | ~0 à `8+0,08` ; 40/15 reste sous pression | aucun test décidé |
| table, récrire une même position | jamais une entrée plus profonde | récrite à quatre plis près, six en PV : +2,56 ± 2,58 (T-0123) | ~0 à +5 | une autre marge, ou la même sur une base neuve |
| futilité des tranquilles, la profondeur qui lit sa marge | celle du nœud, jusqu'à 6 | celle que la LMR laissera, note comprise, + 90 au-dessus d'`alpha` : −1,47 ± 2,61 (T-0133) | ~0 | une base neuve |
| extension négative | 3 plis, aux nœuds de coupure aussi | contre 1 pli +4,82 ± 2,60 (T-0131), au groupe | inconnue | 2 et 4 plis |
| aspiration, échec par le haut | un pli de moins à chaque échec de suite | +2,29 ± 1,80 (T-0142) | inconnue | un plancher |
| ProbCut (`PROBCUT_MARGIN`, `PROBCUT_IMPROVING`) | 180, 64 de moins si la position s'améliore, dès la profondeur 3 | contre rien, +4,84 ± 2,55 (T-0154) | inconnue | SPSA (T-0179) |
| réduction du coup nul | `3 + d / 3` | un pli de plus sans prise facile : −1,92 ± 2,54 (T-0129) | inconnue | l'écart à bêta, en queue |
| temps quand `Ponder` est permis | rien de plus | ponder d'un camp +67,63 ± 9,19 contre le jumeau | 16 à 28 | B-0067 |
| bonus de profondeur d'un verdict de table | 6, comme Stockfish | aucune mesure | inconnue | après T-0043 |
| table dans la quiescence | sonde, coup, valeur et écriture à la profondeur 0, l'évaluation dans l'entrée | +11,38 ± 2,60 contre rien | inconnue | SPSA |

## F-0011 — La force absolue estimée du moteur sur la liste CCRL 40/15 : 3 464 ± 20, quatre adversaires, au 23 déc. 2026

> statut : mesuré · preuve : J-2026-12-23-W, J-2026-12-23-B, J-2026-12-12-Y, J-2026-12-12-D, J-2026-12-03-G, J-2026-12-01-R, J-2026-11-18-AE, J-2026-12-24-AX · source : `classes.yml`, dix-huit jobs du 23 déc., dix-huit du 12, l'étalonnage du 3 · date : 2026-12-23

Liste 40/15 de la CCRL, 1 CPU, n10r16h512e au second `θ` (`73e03989`), en
AVX2, banc vérifié (D-0054) : livre `8moves_v3`, tables aux adversaires.
Willow **3 482 ± 37**, akimbo **3 464 ± 37**, Texel **3 471 ± 37** (80
parties chacun), Stockfish 19 **3 385 ± 64** (48) ; combinés, **3 464 ± 20**,
p = 0,074. **Stockfish 19 s'écarte** des trois autres, −88 ± 68 ; sans lui,
3 473 ± 22. Une série **non séparée** de celle du 12 déc. (N10r16h512,
`32041a7`), 3 455 ± 18. **La règle** (D-0051) : un chiffre absolu ne vaut
qu'à moins de ~100 de l'estimation. Le banc retrouve la liste (biais
+32 ± 40) : rien de retranché. Les séries d'avant se
comparent selon D-0053.

## F-0013 — La quiescence ne teste pas la nulle après une parade tranquille : le correctif est écrit, arrêté par son critère

> statut : mesuré · preuve : J-2026-11-18-AG, J-2026-11-18-BU, J-2026-12-24-AX · source : C31, deux matchs de 3 000 parties à `8+0,08`, relevés le 30 sept. 2026 · date : 2026-09-30

`negamax` teste la nulle par règle à chaque nœud ; la quiescence ne la
teste pas, et une parade tranquille, en échec, peut atteindre le centième
demi-coup ou répéter une position du chemin : l'enfant est évalué comme
si la partie continuait. Signature : les avertissements « PV continues
after fifty-move rule » et « … after threefold repetition » côté
ShallowRed, environ un pour 1 000 parties à `8+0,08`. Le correctif, trois
tests et sept défauts injectés, est la rustine
`tools/attic/c31-nulle-quiescence.patch` : −2,43 ± 5,36 en commun, mais la
borne haute d'un des deux matchs à −0,27, d'où l'arrêt par le critère d'un
correctif de règle. Il n'est pas démontré coûteux. Le remesurer demande
un fait technique neuf, jamais une seconde chance. Les échecs tranquilles
en quiescence (C51) ne se rouvrent qu'avec elle.

## F-0014 — La relation de budget : parties × Elo ≈ 59 256 sur dix-huit SPRT, et elle tient aux deux cadences mesurées

> statut : mesuré · preuve : J-2026-11-18-AV, J-2026-12-24-AX · source : les dix-huit SPRT du projet jusqu'au 22 sept. 2026, `parties × Elo` de chacun · date : 2026-09-22

`parties × Elo` vaut 59 256 en médiane sur dix-huit SPRT, de 45 933 à
80 178 : un budget estimé se lit à ± 50 %. Elle ne suit pas la cadence,
à `1+0,01` et `8+0,08` : quatre techniques mesurées aux deux rendent des
rapports de 0,85 à 1,12, quand leur Elo change d'un facteur 2,5 et
parfois de signe. Ses réserves : J-2026-12-24-AX. Elle dimensionne un match par l'Elo attendu à SA
cadence ; tiré d'un verdict à `1+0,01`, ce budget n'est qu'un majorant.
Elle ne vaut pas pour un SPRT coupé par le plafond, dont l'effectif n'est
pas choisi par l'effet.

## F-0015 — Doubler le temps vaut +107,7 ± 8,2 Elo et +1,38 ± 0,28 pli à 8+0,08 : un pli vaut 60 à 105 Elo

> statut : mesuré · preuve : J-2026-11-18-T, J-2026-09-22-F · source : l'étalon du 24 sept. 2026, `16+0,16` contre `8+0,08`, deux matchs sur runner et une sonde des plis ; `CLAUDE.md`, « Ce qui compte comme preuve », jusqu'au 23 nov. 2026 · date : 2026-09-24

L'unité commune des chantiers est le pli : un gain de vitesse ou de temps
s'y convertit, 1,36 pli par doublement de temps en conteneur, stable sur
quatre doublements (J-2026-09-22-F). L'étalon les convertit en Elo :
`16+0,16` contre `8+0,08`, exactement un doublement, rend +107,7 ± 8,2 Elo
et +1,38 ± 0,28 pli, soit 60 à 105 Elo par pli, bornes croisées.
L'incertitude vient presque toute des plis (± 20 %). Le binaire de base et
le livre de 500 d'alors : un étalon d'avant le 6 oct. 2026 (ADR-0031).

## F-0016 — Ce qu'un job de match.yml tient selon la cadence

> statut : mesuré · preuve : J-2026-12-23-BA, J-2026-11-24-A, J-2026-11-23-E, J-2026-11-23-H, fichier:.github/workflows/match.yml · source : `tools/README.md` jusqu'au 24 nov. 2026, les verdicts du n° 23 · date : 2026-12-23

À `8+0,08`, concurrence 3, depuis C21 : 6,4 à 7,25 s par partie, 2 900 à
3 200 parties sous le plafond de 350 minutes. À longueur fixe, un job rend
± 6 à 8 Elo, quatre jobs (11 200 parties) ± 3,1 à 4,0, en 1/√n ; un SPRT
d'un job tranche ~20 Elo et plus (F-0014). À `30+0,3`, en demander 700
(~740 à 830, déduit, jamais remesuré). `force.yml` : 300 parties à
60+0,6. Profondeur médiane d'une recherche à froid sur douze positions de
parties, binaire de septembre : 8,5, 12,5 et 17 à `1+0,01`, `8+0,08` et
`30+0,3`. **En partie, le moteur du 23 déc. 2026 joue à 17** de médiane à
`8+0,08`, quartiles 15,5 et 19, sur 5 101 coups.

## F-0017 — Les runners changent de modèle d'un job à l'autre

> statut : mesuré · preuve : J-2026-11-23-J, J-2026-11-23-H, J-2026-11-18-J, J-2026-11-18-AE · source : les étalonnages de `match.yml` et `force.yml`, sept. à nov. 2026 · date : 2026-11-06

EPYC 7763, 9V74 et 9V45, Xeon 8370C et 6973P-C ; deux cœurs physiques,
deux fils par cœur. Au binaire de septembre, sans réseau : 2,02 à 4,06 M
n/s au banc la même nuit, profondeur 10 à 12 en 250 ms. Avec le réseau,
octobre et novembre : 1,57 à 3,04 M n/s, profondeur 13 à 16. Un match sur
un seul modèle peut s'écarter (N5l : +43 sur un 9V45, +26 sur trois 7763).
Des n/s ne se comparent qu'au même binaire.

## F-0018 — Le livre de 15 000 ouvertures tient jusqu'à soixante jobs

> statut : mesuré · preuve : J-2026-10-06-F, J-2026-11-23-J · source : `tools/README.md` jusqu'au 24 nov. 2026 · date : 2026-10-06

`tools/book.epd` (n° 11) : 15 000 positions, 8 demi-coups, ≤ 80
centièmes, tirées au code d'`ab44f2a`. Un job en tire 1 500 distinctes ;
la variance d'une mise en commun reste sous ~× 1,15 jusqu'à soixante jobs
(× 6,4 avec le livre de 500) : la condition d'ADR-0034. Au-delà, un livre
plus grand.

## F-0019 — Le balayage de search.rs, en deux morceaux : 131 à 216 minutes chacun sur 350, en décembre 2026

> statut : mesuré · preuve : J-2026-12-24-AB, J-2026-11-23-J, J-2026-11-24-L, J-2026-11-26-F · source : les jobs « Mutation — search.rs » des huit balayages du 3 au 22 déc., lus à l'API · date : 2026-12-24

D'une semaine à l'autre l'écart suit le runner (F-0017) autant que le
fichier. Entier, il prenait 208 à 264 minutes en novembre ; un job coupé
rend un résumé `INCOMPLET`, et la mesure du fichier est perdue.

## F-0021 — La dispersion du rejeu : 4,7 % par tour apparié ; cent vingt tours séparent ~1 %

> statut : mesuré · preuve : J-2026-10-20-D, J-2026-10-20-E, J-2026-12-22-K · source : `tools/README.md`, « Vérifier, et mesurer un temps », jusqu'au 24 nov. 2026 · date : 2026-10-20

Au rejeu (`tools/sonde-inference/rejeu.py`), dans le conteneur de
session, l'écart de temps entre deux binaires au même arbre varie de
4,7 % d'un tour apparié à l'autre : vingt tours ne résolvent que ~3 %.
Cent vingt rendent ± 0,9 à 1,0 % : le produit en AVX2, −5,09 %, IC −6,07
à −4,11 ; le cache des recalculs, +0,46 %, IC −0,42 à +1,34. Une autre
machine ou un autre réseau se remesure : 15,8 % par tour le 22 déc., où
le rejeu entrelacé (`tools/rejeu-entrelace.py`) a rendu ± 1,4 % en
vingt-cinq tours (J-2026-12-22-K).

## F-0022 — Chaque job d'un match porte un écart propre d'écart-type 1,87 Elo, que ses parties n'expliquent pas

> statut : mesuré · preuve : J-2026-12-22-J, fichier:tools/references/dispersion-matchs-2026-12-22.tsv · source : `tools/dispersion-matchs.py`, les 537 jobs groupés de `match.yml`, 23 sept. au 22 déc. · date : 2026-12-22

Sur 136 groupes de jobs du même match, Σχ² / Σddl = 1,30 (à 95 %, 1,11 à
1,49), soit un écart propre à chaque job d'écart-type τ = 1,87 Elo (1,16
à 2,40). Il tient au job entier : ni aux processus, ni au moment du
match, ni au modèle du runner. Sa cause, l'instance de machine par
élimination, est supposée. L'intervalle à lire est √(se² + τ²/k) à k jobs
égaux (ADR-0051) : quatre jobs de 2 800 rendent ± 3,5 au lieu de ± 2,9.
