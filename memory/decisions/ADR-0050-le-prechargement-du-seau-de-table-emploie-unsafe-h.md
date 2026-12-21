<!-- socle: couche=decisions zone=publique -->
# ADR-0050 — Le préchargement du seau de table emploie unsafe, hors de l'inférence, à la seule fonction TranspositionTable::prefetch

> statut : acceptée · date : 2026-12-21 · ref : ADR-0039@7e068c39, C-0017@ce90b6f7, B-0120@d62aa24b, T-0089@0d557f24, L-0052@18ee0d8c, J-2026-12-19-M@82ce9a18, J-2026-12-19-P@ddbc4501, ADR-0036@4ed19145, ADR-0038@280dd26c, ADR-0031@68603ba7, F-0015@53b952b5 · lu : decisions@a02e5826

## Contexte

ADR-0039 admet l'`unsafe` pour le SIMD de l'inférence, « et pour lui
seul », confiné à un module de `engine/src/nnue.rs`. B-0120 demandait de
précharger le seau de table de l'enfant dès qu'il est joué, comme
Stockfish : `_mm_prefetch` exige un bloc `unsafe`, et
`std::hint::prefetch_read` n'est pas stable. Théo, le 14 déc. 2026
(C-0017@ce90b6f7) : la perf long terme passe avant les décisions passées, on
teste si c'est mieux, puis on arbitre.

Deux variantes ont été mesurées au rejeu, la règle écrite avant
(J-2026-12-19-M) : U, `_mm_prefetch` dans un bloc `unsafe` ; S, une
lecture atomique de la première entrée du seau, sans `unsafe`. Les deux
cherchent le même arbre que la base : le banc, les six positions au
réseau et les 28 420 926 nœuds de chaque passe du corpus. Sur cent vingt
tours appariés (J-2026-12-19-P) :
- U : × 0,9284 du temps, IC 95 % × 0,9132 à × 0,9429 ;
- S : × 0,9904, IC × 0,9815 à × 1,0019, sans gain démontré ;
- U sur S : × 0,9342, IC × 0,9241 à × 0,9465.

Le code machine dit pourquoi S ne rend rien : `black_box` recopie sur
la pile la valeur lue, et ce stockage attend la mémoire comme une vraie
lecture. Une lecture sûre doit être gardée par quelque chose, sans quoi
le compilateur la retire, et c'est cette garde qui coûte ici ; aucune
autre variante sûre n'a été mesurée.

## Décision

L'`unsafe` est admis aussi dans `TranspositionTable::prefetch`
(`engine/src/tt.rs`), une fonction, un bloc, une instruction :
`_mm_prefetch::<_MM_HINT_T0>` sur l'adresse d'un seau de la table. La
fonction porte `#[allow(unsafe_code)]` ; la lint de l'espace de travail
reste à `deny`, et tout le reste du moteur refuse encore l'`unsafe`.

Les conditions d'ADR-0039 valent, adaptées à un préchargement :
- **derrière la cible de compilation** : le bloc n'existe qu'en
  `x86_64`, où l'instruction fait partie du jeu de base ; ailleurs, la
  fonction ne fait rien ;
- **au même arbre** : un préchargement ne lit ni n'écrit rien que le
  programme observe, il n'y a donc pas de version scalaire à
  confronter. Ce qui le garde : `precharger_un_seau_ne_change_aucune_sonde`
  (`engine/src/tt.rs`), le banc, et l'empreinte des quatre systèmes
  d'ADR-0031, dont Apple Silicon, où la fonction est vide ;
- **entré parce qu'il rend du temps à arbre identique** : × 0,928 au
  rejeu, la règle écrite avant appliquée telle quelle. Par F-0015, si ce
  temps se convertit comme un doublement, de l'ordre de +9 à +14 Elo à
  `8+0,08` ; l'arbre étant le même, aucun match ne le mesure (ADR-0036).

Ce que l'arbitrage de C-0017@ce90b6f7 tranche ici se résout par la mesure et par
l'objectif de qualité à long terme (ADR-0038) : une instruction qui ne
peut rien observer, confinée à une fonction, contre 7 % du temps d'un
nœud. Une autre fonction qui voudrait de l'`unsafe` demande sa propre
ADR, sa propre mesure.

## Conséquences

`AGENTS.md`, section « Style », nomme ce second confinement. Le cliquet
de mutation compte un survivant de plus dans `tt.rs` : vider `prefetch`
ne change rien qu'un test puisse voir, et c'est le propre d'un
préchargement. La règle « un nœud sans profondeur passe en quiescence »
s'écrit une fois, `has_depth_left` (`engine/src/search.rs`), pour
l'aiguillage et pour le préchargement, si bien qu'aucun mutant de la
condition ne survit.

Sur `aarch64`, rien n'est préchargé : les binaires Mac Apple Silicon
n'y gagnent rien, et cherchent le même arbre. Un préchargement pour
`aarch64` reste à regarder, sans mesure à ce jour.

Le défaire : remplacer le corps de `prefetch` par celui de
`tools/attic/t0089-prechargement-atomique.patch`, qui retire l'`unsafe`
et le temps gagné, ou retirer l'appel dans `search_node`. L'arbre ne
change dans aucun des deux cas.
