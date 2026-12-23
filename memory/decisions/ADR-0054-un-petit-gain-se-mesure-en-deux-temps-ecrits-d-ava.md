<!-- socle: couche=decisions zone=publique -->
# ADR-0054 — Un petit gain se mesure en deux temps écrits d'avance : douze jobs, puis douze de plus si le premier regard ne tranche pas

> statut : acceptée · date : 2026-12-23 · ref : D-0106@55d836d8, ADR-0051@7c4a4f4b, F-0022@fa7e964e, J-2026-12-23-BF@a7871d5e, T-0118@3528a62e, T-0123@12d6c1b1, T-0124@24f59fbb, T-0128@918a8625, T-0129@7fd447d3, T-0130@acd073dc, T-0131@1927163d, T-0132@c0aaaf30, T-0133@e69b9eb2, T-0135@ad9928bb, T-0137@d6c0e734, T-0138@a8ddcaf7 · lu : decisions@a987d814

## Contexte

Un match de douze jobs de 1 400 parties rend ± 2,6 Elo « A LIRE » : un vrai +2,5 n'y passe qu'une fois
sur deux. T-0123 vient de s'arrêter à +2,56 ± 2,58, borne basse à −0,01, et lui ajouter des jobs après
avoir lu son score aurait gonflé les faux gains : on ne prolonge jamais un match qui a passé.

Prévue d'avance, la même prolongation ne biaise rien. Simulé le 23 déc. 2026, chaque job avec son bruit
(4,13) et son écart propre (1,87), 40 000 matchs par case :

| règle | faux gain | un vrai +1,5, +2,5, +4 adopté | jobs en moyenne, à 0 et à +2,5 |
|---|---|---|---|
| douze jobs, borne basse au-dessus de zéro | 2,5 % | 21, 48, 86 % | 12, 12 |
| **deux temps** | **2,4 %** | **31, 70, 98 %** | **14,6, 17,8** |
| vingt-quatre jobs d'office | 2,5 % | 36, 77, 99 % | 24, 24 |

## Décision

**Une technique dont on attend moins de ~4 Elo se mesure en deux temps**, écrits avant son premier job.
H est le demi-intervalle « A LIRE » (ADR-0051), celui que `tools/mettre-en-commun.sh` imprime.

1. **Douze jobs, lus une fois tous finis.** Point ≥ 1,112 H (≈ +2,9) : adoptée. Point ≤ 0,383 H
   (≈ +1,0) : abandonnée. Entre les deux : douze jobs de plus, aux mêmes commits, même cadence, même
   livre, graines neuves, en tête de la file.
2. **Vingt-quatre jobs, lus une fois tous finis**, les vingt-quatre mis en commun. Point ≥ 1,112 H
   (≈ +2,0) : adoptée. Sinon, non. **Jamais de troisième regard.**

1,112 est 2,18 / 1,96 : le seuil de Pocock à deux regards, au risque unilatéral de 2,5 % ; 0,383 est
0,75 / 1,96. Un point qui a passé au premier regard ne se prolonge pas pour l'affiner.

**Un job ne fait plus tomber un gain à lui seul.** Les critères écrits jusqu'ici ajoutaient « qu'aucun
job n'ait sa borne haute sous zéro » : elle ne retire que 0,2 point de faux gains et fait rater six
vrais +2,5 sur cent en deux temps, davantage à mesure que les jobs s'ajoutent. Les jobs ne se lisent un
à un que si `mettre-en-commun.sh` dit le groupe non homogène, comme le skill `rendre-un-verdict`.

**Elle vaut** pour les neuf matchs de la file sans aucun job lancé le 23 déc. à 23 h 6, heure de Paris
(T-0118, T-0129, T-0131, T-0130, T-0132, T-0124, `echr`, `capp`, `plein`), dont elle remplace le
critère et la puissance, pas l'attendu ; puis pour T-0135, T-0137 et les suivants. **T-0133 et T-0128**,
déjà lancés, gardent le leur, sans prolongation. Un réseau, un correctif de règle et un retrait
gardent leurs critères.

## Conséquences

- **Par heure de runner, elle ne gagne rien** : ~6 % d'Elo en moins pour cent jobs, à la simulation.
  Elle tire davantage de chaque candidat, plus long à trouver qu'à mesurer. Si la file déborde en
  permanence et que des candidats s'y périment, douze jobs simples redeviennent meilleurs.
- La file en cours s'allonge d'environ un tiers au plus.
- Le verdict dit son regard : un gain adopté au premier est un peu surestimé, comme tout score lu à son
  seuil.
- Tant que T-0138 n'est pas faite, les skills `lancer-un-match` et `rendre-un-verdict` disent encore
  l'ancien critère : cette décision prime.
- Pour la défaire : revenir au critère d'ADR-0051 pour les matchs pas encore lancés, jamais pour un
  match commencé.
