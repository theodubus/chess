<!-- socle: couche=backlog zone=publique -->
# B-0033 — Faire comparer les nœuds au test de déterminisme de la recherche

> statut : fait · origine : J-2026-11-12-H · après : B-0044 · lu : backlog@1b79ad04 · ref : J-2026-12-26-AY

Le test `la_recherche_est_deterministe` de `engine/src/search.rs` compare
le coup rendu par deux recherches identiques, à la profondeur 4, sur une
position. L'invariant du moteur est plus fort : à un fil, la recherche
est déterministe au nœud près. Un relecteur l'a mesuré le 12 nov. 2026,
sans que l'agent le reproduise : un hasard non seedé injecté dans la note
des coups tranquilles change le compte de nœuds 300 fois sur 300, et le
coup 156 fois seulement. Le test laisserait donc passer la faute une fois
sur deux.

**Sorti de la réserve le 24 déc.** : son déclencheur, un lot qui touche `engine/src/search.rs`, est passé cinq fois sans qu'il se mène.
Dans JA-0009, qui change cette recherche à chaque verdict.

## Satisfait quand

- [x] la mesure du relecteur est reproduite, le hasard injecté puis retiré
- [x] le test compare aussi le compte de nœuds, sur plusieurs positions
- [x] il échoue sur le code où le hasard est injecté, et passe sur `main`
