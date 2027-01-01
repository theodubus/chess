<!-- socle: couche=backlog zone=publique -->
# B-0154 — Creuser le remplacement d'une même position dans la table, que T-0123 laisse à +2,56 ± 2,58

> statut : fait · origine : J-2026-12-23-BE · lu : backlog@63d7339c · ref : J-2027-01-01-B

Théo, le 23 déc. : « On etait pas loin d'adopter, y'a un autre sujet pour creuser si y'a pas un gain
a aller chercher de ce côté là ? » T-0123 a rendu **+2,56 ± 2,58 Elo** à `8+0,08`, borne basse à
−0,01 : pas démontré, sans doute un petit gain (J-2026-12-23-AX). Son arbre est à × 0,986 à la
profondeur 12, × 0,926 (0,856 à 1,021) à la 16, plus près de la partie (J-2026-12-23-BC).

**Ce que son match n'a pas mesuré**, le candidat ne portant que `regle` à quatre plis, six en variante
principale :
1. **`regle+coup`**, la forme entière d'Obsidian : quand l'entrée profonde résiste, elle prend quand
   même le coup nouveau. Écartée à la profondeur 12 pour 0,6 % d'arbre, moins que le bruit de l'écran ;
2. **une borne exacte récrit toujours**, comme Stockfish (de mémoire, à relire à son source avant
   d'écrire) : jamais essayée ici ;
3. **la marge** : deux, huit plis, ou aucune résistance.

**Un piège** : la quiescence ne récrit jamais une entrée de la recherche ; l'inverse portait l'arbre à
× 1,052 (B-0108). Et la même forme ne se rejoue pas telle quelle : ce serait prolonger un match après
avoir vu son score. Une forme neuve, ou une base changée par les gagnants de la file, est un fait neuf.

**Attendu**, confiance faible : 0 à +5 Elo, le point vers +2. **Coût** : un écran de quelques minutes,
puis un match ; un vrai +2,5 passe une fois sur deux à douze jobs (± 2,6), trois fois sur quatre à
vingt-quatre (± 1,8), environ soixante heures de runner. **Plus loin** : la table est sous pression aux
cadences longues (F-0010), où la règle peut valoir davantage ; un gagnant s'y contrôle.

## Satisfait quand

- [x] les trois formes à l'écran, à la profondeur que le moteur joue, l'attendu écrit avant, au journal (J-2026-12-23-BK)
- [x] celle qu'il désigne : son verdict à `8+0,08`, l'attendu, le critère et la puissance écrits avant : +5,69 ± 2,53 (J-2027-01-01-B), qui entre par T-0220
