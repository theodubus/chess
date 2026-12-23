<!-- socle: couche=backlog zone=publique -->
# T-0130 — Mesurer la valeur de la table comme évaluation de la futilité inverse

> statut : ouvert · origine : J-2026-12-23-AG · besoin : B-0112 · lu : backlog@3ef58755

La futilité inverse lit l'évaluation statique corrigée ; à l'écran, y lire la valeur
de la table quand sa borne le permet rend l'arbre à × 0,974 (0,949 à 0,999). Au coup
nul en plus, × 0,981 : la forme seule d'abord. Aucun test de Stockfish lu ne chiffre
cette forme à elle seule dans la recherche principale.

**Écrit le 23 déc.** (`tools/attic/t0130-futilite-inverse-par-la-table.patch`), ses tests
passent ; il rend l'arbre d'`evtt` au nœud près (J-2026-12-23-AO).

## Fait quand

- [x] le candidat, à l'arbre de sa variante au nœud près, commité puis révoqué, sa rustine à l'attic (J-2026-12-23-AP)
- [ ] son verdict à `8+0,08`, l'attendu et le critère écrits avant, au journal
