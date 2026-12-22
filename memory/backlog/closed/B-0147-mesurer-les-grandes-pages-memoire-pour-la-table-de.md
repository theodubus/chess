<!-- socle: couche=backlog zone=publique -->
# B-0147 — Mesurer les grandes pages mémoire pour la table de transposition et le réseau, à arbre identique

> statut : fait · origine : J-2026-12-22-Q · lu : backlog@a5017967 · ref : J-2026-12-22-BL

Vu par la revue de L-0060 : lancé avec `GLIBC_TUNABLES=glibc.malloc.hugetlb=1`,
qui demande au noyau des pages de 2 Mo pour les grandes allocations, le
moteur de `main` passe à **× 0,949 du temps** au rejeu entrelacé, au même
arbre — sept tours, une seule fois, dans le conteneur, où le noyau est en
`madvise`. La table de transposition et la table de poids du réseau
(12,6 Mo) se lisent au hasard : chaque accès y paie souvent une
traduction d'adresse que de grandes pages épargnent. Stockfish le fait
pour sa table (à relire au source).

**Marge estimée** : 5 % de temps valent +6 à +8 Elo par l'étalon
(F-0015 et les ~81 Elo par doublement de B-0021), confiance faible tant
que la mesure n'est pas refaite avec un témoin. **Coût** : quelques
lignes, le rejeu pour verdict, aucun match, l'arbre ne changeant pas
(ADR-0036).

**À trancher** : par quel moyen. `madvise(MADV_HUGEPAGE)` demande un bloc
`unsafe` hors de l'inférence, ce qu'ADR-0050 n'admet que pour le
préchargement : une décision nouvelle, sur mesure. Et l'effet dépend du
réglage du noyau : relever celui des runners, dire ce qu'il vaut pour la
machine de la CCRL et sous Windows, où rien ne doit changer.

## Satisfait quand

- [x] le temps avec et sans grandes pages, au même arbre, avec un témoin, la règle écrite avant, sur le conteneur et sur un runner dont le réglage du noyau est relevé (J-2026-12-22-AF, J-2026-12-22-BL)
- [x] s'il est démontré, le moteur les demande lui-même, et la décision qui admet le moyen est écrite ; sinon le besoin se clôt sur sa mesure (ADR-0052, J-2026-12-22-AR)
