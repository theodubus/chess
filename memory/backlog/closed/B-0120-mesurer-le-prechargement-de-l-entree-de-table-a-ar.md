<!-- socle: couche=backlog zone=publique -->
# B-0120 — Mesurer le préchargement de l'entrée de table, à arbre identique

> statut : fait · origine : J-2026-12-14-M · lu : backlog@c3b82055 · ref : J-2026-12-21-B

Relevé de T-0063 (J-2026-12-14-J), ligne 37, écartée puis reprise sur la
question de Théo (J-2026-12-14-M, C-0017). Stockfish 19 (`sf_19`, commit
`edb0d9db6731`) précharge l'entrée de table de l'enfant dès que sa clé est
connue, avant le travail du coup : la latence mémoire se recouvre avec la
mise à jour de l'accumulateur. Le moteur ne précharge rien.

**Attendu**, inférence de confiance faible : 0 à 5 % de nœuds par
seconde, soit +0 à +7 Elo par la conversion de F-0015 (doubler le temps
vaut +107,7 à `8+0,08`) ; la ligne 37 disait ≤ +2, sans cette conversion.
**Coût** : ~20 lignes ; l'arbre ne change pas, donc nœuds identiques au
bit près puis le temps au rejeu avec le réseau (skill
`mesurer-l-inference`), sans match (ADR-0036). **La décision en cause** :
`_mm_prefetch` exige un bloc `unsafe` (vérifié : `rustc` 1.98 le refuse
sans lui, et `std::hint::prefetch_read` est instable), qu'ADR-0039
confine au SIMD de `engine/src/nnue.rs`. Selon C-0017, on mesure d'abord,
la variante `unsafe` et une variante sûre (une lecture atomique de
l'entrée, qui touche sa ligne de cache), puis on arbitre.

## Satisfait quand

- [x] les deux variantes, l'`unsafe` et la lecture atomique, cherchent le même arbre que la base, au nœud près
- [x] leur temps au rejeu, apparié et à la puissance écrite avant, au journal
- [x] la variante retenue entre si elle rend du temps, et une ADR dit ce qu'elle change à ADR-0039, ou l'idée est close sur sa mesure
