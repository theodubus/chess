<!-- socle: couche=backlog zone=publique -->
# B-0108 — Mesurer la table de transposition dans la quiescence

> statut : fait · origine : J-2026-12-14-J · lu : backlog@2ea3edd0 · ref : J-2026-12-22-AP

Relevé de T-0063 (J-2026-12-14-J), rang 1. La quiescence ne sonde ni
n'écrit la table de transposition (`engine/src/search.rs`, `quiescence`) :
« hors périmètre, assumé — à mesurer plus tard, pas à supposer », écrit
quand la table est entrée (C9, `0eaa1bc`, septembre), et jamais mesuré
depuis, alors que 90 % des nœuds étaient des nœuds de quiescence
(mesuré le 14 sept. 2026, sur la base d'alors ; l'écran le remesure).

**La forme de référence**, lue dans Stockfish 19 (`sf_19`, commit `edb0d9db6731`), `src/search.cpp`, `qsearch`,
étapes 3, 4 et 10 : sonde à l'entrée ; coupure aux nœuds non PV quand la
borne le permet, à la profondeur de quiescence ; le coup de la table en
tête ; la valeur de la table comme meilleure estimation que le stand pat
quand sa borne le permet ; écriture de la borne et du meilleur coup en
sortie, à une profondeur propre à la quiescence. Les variantes à
l'écran : la sonde, sa coupure et son coup seuls ; puis l'écriture ;
puis la valeur de la table au stand pat.

**Attendu**, inférence de confiance faible : +3 à +20 Elo à `8+0,08`.
Ce qui peut le rendre nul ou négatif : un accès mémoire de plus à 90 %
des nœuds, et des entrées de profondeur nulle qui pressent la table
(C28, la pression de 60+0,6 coûtait −19,42) — les seaux les protègent,
à vérifier au rejeu en cadence longue. **Coût** : ~80 lignes et leurs
tests (une profondeur de quiescence dans `tt.rs`, distincte de toute
profondeur de la recherche ; le coup de la table dans le sélecteur de la
quiescence) ; l'écran au rejeu, arbre et temps ; un match de quatre jobs.

**Complément de T-0064** (J-2026-12-14-P) : en échec, la quiescence
d'Obsidian et de Berserk ne cherche plus aucune esquive tranquille dès
qu'un coup a rendu un score au-dessus des pertes (Obsidian `19554e1`,
« 1.55 +- 1.66 » à `8.0+0.08s` ; Berserk `d81bf31`, « 2.88 +- 2.32 » à
10+0,1). Le mat reste vu par le compte des coups légaux, fait avant
l'élagage. Il passe au même écran que la table dans la quiescence.

## Satisfait quand

- [x] la sonde, l'écriture et la valeur de la table en quiescence : passé à l'écran (skill `passer-a-l-ecran`), l'attendu écrit avant
- [x] ce que l'écran désigne parmi la sonde, l'écriture et la valeur de la table en quiescence : son verdict à `8+0,08`, au journal (J-2026-12-22-AP)
