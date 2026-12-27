<!-- socle: couche=backlog zone=publique -->
# B-0111 — Mesurer les rattrapages de la LMR de Stockfish 19

> statut : fait · origine : J-2026-12-14-J · lu : backlog@2ea3edd0 · ref : J-2026-12-27-C

Relevé de T-0063 (J-2026-12-14-J), rang 4. La réduction du moteur vient
de sa table, de deux plis aux nœuds de coupure (C63) et de la note du
tranquille (n° 23) ; sa re-recherche se fait à profondeur pleine. Stockfish 19 (`sf_19`, commit `edb0d9db6731`),
`src/search.cpp`, étapes 18, 19 et 22, y ajoute :

1. **la re-recherche plus ou moins profonde** selon le résultat de la
   recherche réduite (`doDeeperSearch`, `doShallowerSearch`) ;
2. **plus de réduction quand l'enfant a souvent coupé** (`cutoffCnt`) ;
3. **plus de réduction quand le coup de la table est une capture**
   (`ttCapture`) ;
4. **moins de réduction quand la correction de l'évaluation est
   grande** (`|correctionValue|`) ;
5. **la réduction selon `alpha − eval`** ;
6. **les nœuds « tout », ni PV ni coupure, réduits davantage**
   (`allNode`) ;
7. **la profondeur des coups suivants abaissée de trois plis** dès qu'un
   coup relève alpha, entre les profondeurs 4 et 11 ;
8. **la continuation mise à jour après une re-recherche** de LMR.

**Attendu**, inférence de confiance faible : +1 à +4 Elo chacun.
**Coût** : ~10 à 40 lignes chacun ; un écran commun, puis un match par
forme désignée. **Un invariant à lire avant** : « une réduction de coup
tardif se rattrape toujours » — la re-recherche moins profonde (1)
rattrape à un pli de moins que la profondeur pleine ; si elle passe,
l'invariant se récrit dans le même lot, sa raison mesurée.

**Complément de T-0064** (J-2026-12-14-P) : la LMR selon la place du
nœud, sa latéralité et sa chaîne critique (Reckless `6463dd3`, « 6.13
+- 3.24 » à `8.0+0.08s`) ; réduite aux nœuds PV d'autant plus que la
fenêtre est large (Reckless `ec4ec41`, « 5.26 +- 3.43 », forme que
Stockfish 19 porte aussi) ; −1 pli quand l'entrée de table est au moins
aussi profonde (Berserk, Obsidian, jamais démontrée). En réserve :
l'optimisme de réduction et une recherche réduite qui peut prolonger.

**L'écran commun** (T-0105, J-2026-12-22-AK) a passé `coupures`, `prof`,
`amoins`, `capt` et `pire`, dont aucune n'est fermée ; T-0113 les mesure.
Les rattrapages 4, 5 et 6 n'y étaient pas.

**Le second écran** (J-2026-12-23-AG) : les rattrapages 4, 5 et 6, écrits au millième de pli
(`corr`, `aev`, `tout`), et la fenêtre de Reckless (`pvf`) sont **fermés** : à réduction
tenue, l'arbre grossit de 3 à 14 %. Le pli de moins de la re-recherche (1) n'entre pas,
+0,85 ± 2,60 (J-2026-12-23-AI) ; le pli de plus quand l'enfant a souvent coupé (2) non plus,
−2,11 ± 2,56 (J-2026-12-23-AV). La profondeur abaissée (7) se relit à réductions tenues : T-0135 ;
`pire`, mesurée par C37, ne se rejoue pas.

## Satisfait quand

- [x] chacun des huit rattrapages de la LMR : passé à l'écran (skill `passer-a-l-ecran`), l'attendu écrit avant
- [x] ce que l'écran désigne parmi chacun des huit rattrapages de la LMR : son verdict à `8+0,08`, au journal (J-2026-12-23-AI, J-2026-12-23-AV, J-2026-12-27-C ; le pli de plus de la re-recherche joue avec T-0180)
