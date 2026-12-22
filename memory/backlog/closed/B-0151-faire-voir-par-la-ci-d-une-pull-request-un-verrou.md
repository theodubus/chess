<!-- socle: couche=backlog zone=publique -->
# B-0151 — Faire voir par la CI d'une pull request un verrou de Cargo resté en arrière dans tools/nnue-train ou ui/wasm

> statut : fait · origine : J-2026-12-22-AL · lu : backlog@3357f57d · ref : J-2026-12-22-BD

`tools/nnue-train` et `ui/wasm` ont leur propre espace de travail et leur
propre `Cargo.lock`, et dépendent du moteur par chemin. Une dépendance
ajoutée au moteur sans y toucher fait échouer tout `cargo … --locked` :
l'entraînement chez Théo (`tools/seance-b148.sh`), `nnue-train.yml` et
`pages.yml`. Vu le 22 déc. sur le candidat des grandes pages, par sa seule
relecture : sur une pull request, `pages.yml` ne regarde pas
`engine/Cargo.toml`, et la version web ne serait tombée qu'après la fusion.

## Satisfait quand

- [x] une pull request qui ajoute une dépendance au moteur sans mettre à jour l'un des deux verrous est rouge avant sa fusion
