<!-- socle: couche=backlog zone=publique -->
# L-0072 — Lot JA-0009 : la dernière forme de la LMR du premier écran, et la profondeur où un écran se lit

> statut : fait · origine : J-2026-12-23-BA · après : T-0135 · lu : backlog@80c8504c · utilisation-début : 62 % @ 2026-12-23T22:50:00Z, 46 % @ 2026-12-27T20:00:00Z · ref : J-2026-12-27-M · utilisation-fin : inconnue

Deux tâches de conteneur, menées pendant que les runners jouent les candidats de L-0069, de L-0070 et
de L-0071. L'écran de T-0135 a montré qu'une forme bornée en profondeur change de taille entre la
profondeur 12, où l'on écrante, et la 17, où l'on joue ; T-0136 le mesure sur les formes dont l'Elo est
connu. T-0135 touche `engine/src/search.rs` dans un candidat révoqué aussitôt, dernier de la file ;
T-0136 ne touche que la mémoire et le skill `passer-a-l-ecran`.

**T-0136 est passée à L-0097** (J-2026-12-27-M) : son code est écrit, elle n'attend plus que des verdicts.
