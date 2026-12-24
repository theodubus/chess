<!-- socle: couche=backlog zone=publique -->
# B-0112 — Mesurer les retours amortis et l'évaluation corrigée par la table

> statut : fait · origine : J-2026-12-14-J · lu : backlog@2ea3edd0 · ref : J-2026-12-24-S

Relevé de T-0063 (J-2026-12-14-J), rang 5. Le moteur rend ses scores
bruts (« fail-soft ») : la futilité inverse rend l'évaluation, le stand
pat aussi, une coupure bêta son meilleur score ; et ses élagages lisent
l'évaluation statique corrigée, jamais la valeur de la table. Stockfish 19 (`sf_19`, commit `edb0d9db6731`),
`src/search.cpp` :

1. **la futilité inverse rend `(661·β + 363·eval) / 1024`** (étape 9) ;
2. **le stand pat rend `(441·best + 583·β) / 1024`**, et la quiescence,
   au-delà de β, `(462·best + 562·β) / 1024` (étapes 4 et 10) ;
3. **une coupure bêta rend `(best·depth + β) / (depth + 1)`** (étape
   23) ;
4. **l'évaluation du nœud remplacée par la valeur de la table** quand sa
   borne le permet (étape 5, « ttValue can be used as a better position
   evaluation »), pour la futilité, le coup nul et les autres élagages.

**Attendu**, inférence de confiance faible : +1 à +4 Elo chacun, +2 à
+8 ensemble. **Coût** : quelques lignes chacun, mais chacun change ce
que reçoit la table, donc l'arbre ; un écran, puis un match par forme
désignée. La part de (4) dans la quiescence attend B-0108.

**Complément de T-0064** (J-2026-12-14-P) : la futilité inverse de
Reckless, marge quadratique sans plafond plus un terme de correction
(`3b50b02`, « 2.07 +- 1.60 »), et sans coupure quand le coup de la table
est tranquille (`ad2a326`, « 2.56 +- 2.05 »), les deux à `8.0+0.08s`.

**Le second écran** (J-2026-12-23-AG) : la coupure amortie (`bmi`) est **fermée**, sans effet
sur l'arbre ; `evtt` part en match (T-0130) ; `rfpmi`, `qsmi` et `rfpcap` grossissent
l'arbre et passent en queue, si des places restent libres.

## Satisfait quand

- [x] chaque retour amorti et la valeur de la table comme évaluation : passé à l'écran (skill `passer-a-l-ecran`), l'attendu écrit avant (J-2026-12-23-T, J-2026-12-23-AG)
- [x] ce que l'écran désigne parmi chaque retour amorti et la valeur de la table comme évaluation : son verdict à `8+0,08`, au journal : `evtt`, +5,52 ± 2,61, entrée au groupe (J-2026-12-24-S, J-2026-12-24-AL) ; `rfpmi`, `qsmi` et `rfpcap` à T-0152
