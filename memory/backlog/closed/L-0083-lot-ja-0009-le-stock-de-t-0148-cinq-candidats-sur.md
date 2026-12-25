<!-- socle: couche=backlog zone=publique -->
# L-0083 — Lot JA-0009 : le stock de T-0148, cinq candidats sur la base de ProbCut

> statut : fait · origine : J-2026-12-25-AN · après : T-0169 · lu : backlog@aca36e82 · utilisation-début : 5 % @ 2026-12-25T15:50:00Z, 56 % @ 2026-12-28T02:00:00Z · ref : J-2026-12-25-AR · utilisation-fin : 14 % @ 2026-12-25T15:50:00Z, 57 % @ 2026-12-28T02:00:00Z

T-0169 seule : cinq rustines de `engine/src/search.rs`, chacune avec ses tests, relues ensemble. Le moteur de `main` ne change pas : chaque
candidat se commite puis se révoque du même push, et sa ligne entre en fin de `tools/file-des-matchs.toml`.

## Revues

### Passe 1 — 2026-12-25

Commits : a91a86b9..7ce39bed
- Bloquant : le critère des cinq matchs omettait le contrôle à 60+0,6 quand l'arbre change de sens (ADR-0055) ; corrigé, J-2026-12-25-AQ
- Ouvre : rien
