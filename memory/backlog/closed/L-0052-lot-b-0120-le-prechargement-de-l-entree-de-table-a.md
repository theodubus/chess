<!-- socle: couche=backlog zone=publique -->
# L-0052 — Lot B-0120 : le préchargement de l'entrée de table, à arbre identique

> statut : fait · origine : J-2026-12-19-L · après : T-0089 · lu : backlog@7fc149ab · utilisation-début : 7 % @ 2026-12-19T22:10:00Z, 54 % @ 2026-12-20T20:00:00Z · ref : J-2026-12-21-B · utilisation-fin : 29 % @ 2026-12-21T12:30:00Z, 4 % @ 2026-12-28T02:00:00Z

T-0089 seule, le premier besoin de JA-0009 dans l'ordre de D-0080 : le
seau de table de l'enfant préchargé dès qu'il est joué, en deux variantes
(`_mm_prefetch` en `unsafe`, une lecture atomique sans), mesurées au
nœud près puis au rejeu avec le réseau (skill `mesurer-l-inference`),
sans match. Il touche `engine/src/tt.rs`, `engine/src/search.rs`, leurs
tests, l'attic, le journal et le chantier actif.

## Revues

### Passe 1 — 2026-12-21

Commits : ec199c8..274a44b
- Ouvre : rien
