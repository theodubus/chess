<!-- socle: couche=backlog zone=publique -->
# L-0061 — Lot B-0147 : les grandes pages mémoire, mesurées au même arbre puis demandées par le moteur si elles paient

> statut : fait · origine : J-2026-12-22-V · après : T-0102 · lu : backlog@ad7931e2 · utilisation-début : 51 % @ 2026-12-22T12:20:00Z, 27 % @ 2026-12-28T14:00:00Z · ref : J-2026-12-22-BL · utilisation-fin : 57 % @ 2026-12-22T22:20:00Z, 50 % @ 2026-12-28T14:00:00Z

T-0102 seule, pendant que L-0058 et L-0059 attendent leurs runners, selon
la règle d'allocation de JA-0009 : elle se mesure dans le conteneur, sans
runner. Elle touche `engine/src/tt.rs`, `engine/src/nnue.rs` et l'outil de
rejeu ; son code n'entre qu'après le lancement du match du `θ`.

## Revues

### Passe 1 — 2026-12-22

Commits : 198e40e4..198e40e4 + arbre de travail ce99c462e54d
- Bloquant : les verrous de `tools/nnue-train` et d'`ui/wasm` sans `libc`, tout `cargo --locked` y échouant, la séance de Théo comprise — corrigé
- Ouvre : B-0151
