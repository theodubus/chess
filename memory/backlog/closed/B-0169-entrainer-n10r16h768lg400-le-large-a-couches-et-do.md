<!-- socle: couche=backlog zone=publique -->
# B-0169 — Entraîner n10r16h768lg400, le large à couches et double activation, à 400 superlots contre n10r16h768g400, et l'embarquer s'il bat le réseau qui joue

> statut : fait · origine : J-2026-12-27-AH · branche : proto/c5-l16x32 · lu : backlog@3e16ab3c · ref : J-2026-12-29-L

Deux verdicts du 27 déc. le désignent : 768 unités valent +9,10 ± 2,67 contre 512 (J-2026-12-27-AE), et des couches à huit bits tiennent leur temps même avec un tiers de leurs sorties mortes, +2,03 ± 2,70 à `8+0,08` et +3,42 ± 5,34 à `60+0,6` (J-2026-12-27-AF). La double activation ranime ces sorties (ADR-0059).

**Un seul levier** : les couches, contre n10r16h768g400, mêmes données, même recette, mêmes 400 superlots. Huit seaux de sortie, quel que soit le verdict des seize (T-0164) : un second levier brouillerait le premier. L'entraînement long, à la forme arrêtée, reste B-0028.

**Ce que j'en attends**, confiance faible : +2, de −6 à +10, contre sa base ; +6, de −5 à +16, contre le réseau qui joue. Les couches coûtent 22 à 29 Elo de temps à 768 unités, contre 15 à 20 à 512.

**La suite**, écrite avant (J-2026-12-27-AH) : relevé, sonde des marges, match contre sa base ; s'il la bat, match contre le réseau qui joue, qui décide de l'embarquement (skill `embarquer-un-reseau`).

**`proto/c5-l16x32`** porte seule les poids non quantifiés de n10r16h512l ; elle se garde jusqu'à ce que ce réseau-ci soit entraîné.

**Si les couches ne sont pas retenues à 768 unités** (Théo, le 28 déc., J-2026-12-28-J) : ce verdict ne dit rien des couches corrigées à 512. Celles de n10r16h512l avaient 47 sorties mortes sur 128, et la double activation n'y a jamais été mesurée. À 512, les couches coûtent 15 à 20 Elo de temps au lieu de 22 à 29 : elles y rendraient environ 8 Elo de plus qu'à 768. Il leur en faut pourtant plus de 9 pour passer devant le large seul (+9,10 ± 2,67).
**La règle, écrite avant le verdict**, confiance faible sur le seuil : un point à −5 ou au-dessus contre n10r16h768g400, et n10r16h512lg400, ~10 h de carte, se propose à Théo avec ce calcul refait ; plus bas, la raison de ne pas le faire s'écrit au journal.

**Jugé le 29 déc.** : `proto/c5-l16x32` peut partir, ses poids ne servant qu'à requantifier un réseau aux 47 sorties mortes ; `reseau/b169` aussi, ses fichiers étant sur `main` (J-2026-12-29-L).

## Satisfait quand

- [x] le réseau entraîné, relevé contre ses attendus, ses sorties mortes comptées : aucune (J-2026-12-29-A)
- [x] son verdict contre n10r16h768g400 au journal : −6,23 ± 2,72 (J-2026-12-29-I), puis, s'il gagne, contre le réseau qui joue
- [x] si les couches ne sont pas retenues à 768 : les couches corrigées à 512 unités proposées à Théo, ou la raison de ne pas le faire écrite, selon la règle ci-dessus
- [x] embarqué si ce dernier a sa borne basse au-dessus de zéro ; sinon la raison, et la forme suivante proposée à Théo (C-0028@803f9765)
