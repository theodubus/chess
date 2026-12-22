<!-- socle: couche=backlog zone=publique -->
# L-0056 — Lot B-0065 : trier les idées non décidées et donner un déclencheur à chaque besoin de la réserve, pendant les matchs de L-0054 et L-0055

> statut : fait · origine : J-2026-12-21-AJ · après : T-0094 · lu : backlog@53e0b819 · utilisation-début : 20 % @ 2026-12-22T01:30:00Z, 13 % @ 2026-12-28T14:00:00Z · ref : J-2026-12-21-AL · utilisation-fin : 28 % @ 2026-12-22T01:30:00Z, 14 % @ 2026-12-28T14:00:00Z

T-0094 seule : le tri de B-0065, monté en priorité haute par D-0093,
mené pendant les matchs de L-0054 et L-0055, puisqu'il n'en attend
aucun. Chaque idée qui attend B-0065 est retenue (elle perd cet
`après` et prend son rang, marge contre coût, ADR-0032) ou abandonnée
avec sa raison (D-0021) ; chaque besoin de la réserve reçoit un
déclencheur qui arrive, ou se propose à Théo pour abandon par une
demande. Il ne touche que `memory/backlog/`, le journal et le chantier
actif : ni code, ni test, ni garde-fou.

## Revues

### Passe 1 — 2026-12-21

Commits : 883d2c0..dcaa5f1

Relue par l'agent sur le dossier court (la mémoire et trois lignes de documentation ; le code de `engine/src/search.rs` est celui de `f9d3d65`, relu à la passe 1 de L-0054) : aucun bloquant. Écartés : B-0061 et B-0064 cochés au tri alors qu'ils attendent D-0096 — la case le dit, et B-0064 était noté « à décider par Théo » ; deux priorités de la table du journal et la case de B-0055, corrigées aussitôt.

- Ouvre : rien
