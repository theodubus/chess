<!-- socle: couche=backlog zone=publique -->
# T-0124 — Écrire et mesurer la clé de la table mêlée au compteur des cinquante coups

> statut : fait · origine : J-2026-12-23-Y · besoin : B-0124 · lu : backlog@eeb1c8a0 · ref : J-2026-12-27-Z

Le second changement de B-0124 : la clé de la table combinée à une clé par seau
du compteur des cinquante coups, tirée une fois à graine fixe (Reckless
`8d7d1dd`, `src/board.rs`). Les tests de `engine/src/search.rs` qui sondent la
table par la clé de la position la calculent comme le candidat ; une valeur
attendue autre que celle de D-0088 demande une demande neuve.

## Fait quand

- [x] son verdict à `8+0,08`, l'attendu et le critère écrits avant, au journal : abandonnée à six jobs, −0,62 ± 3,58 (J-2026-12-27-Z)
