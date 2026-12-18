<!-- socle: couche=backlog zone=publique -->
# B-0138 — La branche de réseau de la séance C5 relevée est supprimée (D-0073)

> statut : fait · origine : J-2026-12-17-AA · lu : backlog@52e906a3 · réserve : une action que le jeton de session ne peut faire, réservée à Théo, sans lot de l'agent · trié : L-0047 · ref : J-2026-12-18-D

D-0073 (Théo, 14 déc.) : une branche `reseau/…` se signale à Théo pour
suppression quand sa séance est relevée, tous ses fichiers sont sur
`main`, identiques, et sa provenance est au journal. `reseau/c5`, la
branche de e125te (séance C5), les remplit depuis la fusion de la pull
request 406 : sa séance relevée (J-2026-12-17-O), ses trois fichiers
identiques sur `main`, vérifiés blob par blob le 17 déc. au soir. Le
jeton de session ne supprime pas de branche (ADR-0033) : T-0080, pour
Théo.

`proto/c5-l16x32` se garde : `raw.bin` et `quantised.bin`, d'où
n10r16h512l se requantifie (J-2026-12-17-U), ne sont que là.

## Satisfait quand

- [x] `reseau/c5` est absente de l'origine (J-2026-12-18-D)
