<!-- socle: couche=backlog zone=publique -->
# T-0113 — Mesurer les formes de la LMR de l'écran commun, une à la fois, dans l'ordre de ce qu'elles ont rendu ailleurs

> statut : fait · origine : J-2026-12-22-AS · besoin : B-0111 · lu : backlog@8fbd3ad9 · ref : J-2026-12-23-AV

Cinq formes ont passé l'écran (J-2026-12-22-AK), où un arbre plus petit
n'est pas un gain : `coupures` (× 0,744, un pli de plus quand l'enfant a
souvent coupé), `prof` (× 0,813, la re-recherche d'un pli plus ou moins
profonde), `amoins` (× 0,708, trois plis de moins après un relèvement
d'`alpha`), `capt` (× 0,916, un pli de plus quand le coup de la table prend)
et `pire` (× 0,876, C37). `double:40` a sa marge à relire d'abord : elle
double la moitié des coups singuliers.

**L'attendu** de chacune : −3 à +5 Elo à 80 %, confiance faible ; **le
critère**, celui d'une technique ajoutée, borne basse « A LIRE » au-dessus de
zéro, aucun job ne le contredisant.

**À faire avant le premier match** : lire au dépôt de Stockfish le test qui
a fait entrer chacune, sa cadence et son gain, et en tirer l'ordre. **Une à
la fois** : elles agissent toutes sur la même réduction, et leur somme ne
dirait pas laquelle coûte. **L'invariant à lire avant `prof`** : une
réduction de coup tardif se rattrape toujours (B-0111). Elles se
rejouent sur le `main` qui suit T-0110, dont la note règle la LMR.

**Relus contre T-0110** (J-2026-12-22-BP) : rejoués sur la base du jour,
`coupures` (× 0,748) et `capt` (× 0,923) réduisent davantage sans mieux
ordonner, comme le groupe qui a rendu −8,01. Leur attendu se récrit avant leur
match ; `prof` (× 0,819) garde la réduction moyenne du témoin.

**Le pli de moins de `prof` n'entre pas** : +0,85 ± 2,60, 16 800 parties
(J-2026-12-23-AI). Reste `coupures`.

## Fait quand

- [x] leur ordre, tiré de leurs tests d'origine, et l'attendu de chacune relu contre eux, au journal : `coupures`, `prof`, `amoins` à deux plis, `capt`, puis `pire` (J-2026-12-22-BK)
- [x] `coupures`, `capt` et `prof` relues à réductions tenues : `capt` fermée, `prof` réduite à son pli de moins, `coupures` avec son décalage (J-2026-12-23-I, J-2026-12-23-J)
- [x] le verdict à `8+0,08` des deux premières, le pli de moins de `prof` et `coupures` (J-2026-12-23-K), et ce qu'il dit d'`amoins` et de `pire` : aucune n'entre (J-2026-12-23-AI, J-2026-12-23-AV) ; `amoins` à T-0135, `pire` ne se rejoue pas
