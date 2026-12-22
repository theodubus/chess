<!-- socle: couche=backlog zone=publique -->
# T-0109 — Faire échouer la CI d'une pull request quand le verrou de tools/nnue-train ou d'ui/wasm ne suit pas le moteur

> statut : fait · origine : J-2026-12-22-AL · besoin : B-0151 · lu : backlog@3357f57d · ref : J-2026-12-22-BD

`cargo metadata --locked` dans `tools/nnue-train` et dans `ui/wasm`, à
chaque push, dans la CI et dans `tools/verify.sh` : il rend 101 quand le
verrou est en retard, sans rien compiler. `ui/` reste un chantier tiers :
la vérification le lit, elle ne le change pas.

## Fait quand

- [x] une dépendance ajoutée à `engine/Cargo.toml` dans une copie fait échouer la vérification sur chacun des deux verrous, constaté
- [x] la vérification tourne dans `tools/verify.sh` et dans la CI, à chaque push
