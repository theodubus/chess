<!-- socle: couche=backlog zone=publique -->
# B-0124 — Mesurer deux changements de la table : le remplacement d'une même position, et la clé mêlée aux cinquante coups

> statut : fait · origine : J-2026-12-14-P · lu : backlog@56847829 · ref : J-2026-12-27-Z

Relevé de T-0064 (J-2026-12-14-P), rang 1 du complément : les deux seules
techniques du relevé mesurées ailleurs sur exactement ce changement, à
notre cadence.

1. **Le remplacement d'une même position.** `TranspositionTable::store`
   (`engine/src/tt.rs`) ne réécrit rien, pas même le coup, quand l'entrée
   de même clé et de même génération est plus profonde. Obsidian
   (`720614a`, `a134514`, `tt.h`) réécrit si `prof + 4 + 2·PV ≥ prof
   stockée`, et Berserk de même : « Elo | 8.93 +- 7.51 (95%) · SPRT |
   8.0+0.08s Threads=1 Hash=64MB · N: 4048 ». **Le test
   `une_entree_profonde_nest_pas_ecrasee_par_une_superficielle` fige
   l'ancienne règle** : le changer demande une demande validée
   (politique, point 2), posée quand ce besoin passe en tâche, avec la
   mesure à l'appui.
2. **La clé de la table mêlée au compteur des cinquante coups**, contre
   les fautes d'histoire du graphe : Reckless (`8d7d1dd`, `9ff4965`,
   `src/board.rs`) combine la clé à une clé par seau du compteur,
   « Elo | 9.74 +- 4.05 (95%) » sur des positions de forteresse et
   « 4.60 +- 3.91 » en non-régression, à `8.0+0.08s` ; Viridithas et
   Obsidian de même. Chez nous la clé est `board.hash()` ; les clés de
   `cozy-chess` étant privées, la nôtre se tire une fois, graine fixe.

**Attendu**, inférence de confiance faible à moyenne : +1 à +6 Elo pour
le premier, +1 à +5 pour le second. **Coût** : ~5 et ~15 lignes ; l'arbre
change, donc un match chacun.

## Satisfait quand

- [x] le remplacement d'Obsidian, la demande sur son test tranchée : son verdict à `8+0,08`, au journal (J-2026-12-23-AX)
- [x] la clé mêlée aux cinquante coups : son verdict à `8+0,08`, au journal, gagnant ou non (J-2026-12-27-Z)
