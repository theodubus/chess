<!-- socle: couche=backlog zone=publique -->
# T-0155 — Compiler le moteur guidé par un profil pris au rejeu avec le réseau, et mesurer le temps rendu à arbre identique

> statut : fait · origine : D-0114 · besoin : B-0157 · lu : backlog@a97fc6c3 · ref : J-2026-12-25-H

Rien dans le dépôt n'a jamais essayé la PGO sur notre moteur ; `Cargo.toml` s'arrête à `lto = "fat"` et `codegen-units = 1`.

1. **Le profil se prend au rejeu, avec le réseau** (`tools/references/corpus-rejeu-n10r16h512e-2026-12-23.pgn`), pas au banc, qui évalue
   à la main.
2. **Le verdict** par `rejeu.yml` (skill `mesurer-l-inference`), nœuds identiques au bit près, l'attendu et la règle écrits avant.
3. **Avant d'entrer** : le composant `llvm-tools` à la toolchain épinglée ; le même arbre sur les quatre systèmes (`tools/binaires.sh`),
   chacun avec son profil ou sans ; les deux côtés d'un match bâtis pareil, `match.yml` et `ref.sh` compris.

## Fait quand

- [x] le temps rendu au rejeu sur les runners, à arbre identique, est au journal contre l'attendu écrit avant
- [x] entrée si la règle le dit, l'empreinte la même sur les quatre systèmes ; sinon sa rustine à l'attic, avec sa raison (refusée, plus lente sur trois runners sur quatre : J-2026-12-25-H)
