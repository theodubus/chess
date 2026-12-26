<!-- socle: couche=backlog zone=publique -->
# T-0185 — Faire comparer les nœuds et plusieurs positions au test de déterminisme, le hasard injecté reproduit puis retiré

> statut : fait · origine : J-2026-11-12-H · besoin : B-0033 · lu : backlog@9c002b86 · ref : J-2026-12-26-AY

`la_recherche_est_deterministe` compare le coup de deux recherches, à la profondeur 4, sur une position. L'invariant est plus fort : à un fil, le compte de nœuds est le même. Un
relecteur l'a vu laisser passer, une fois sur deux, un hasard injecté dans la note des tranquilles (B-0033).

Reproduire d'abord sa mesure, puis récrire le test : le coup, le score et les nœuds, sur plusieurs positions, table neuve à chaque fois. Le hasard injecté ne se commite pas.

## Fait quand

- [x] la part des exécutions où le hasard injecté change le coup, et celle où il change les nœuds, au journal
- [x] le test compare les nœuds sur plusieurs positions ; il échoue à chaque exécution sur le code au hasard injecté, et passe sur `main`
