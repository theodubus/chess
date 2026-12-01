<!-- socle: couche=backlog zone=publique -->
# T-0023 — Les tables Syzygy à 3, 4 et 5 pièces pour les adversaires de classes.yml qui les lisent, et l'étalonnage Texel contre akimbo avant et après

> statut : fait · origine : J-2026-12-01-K · besoin : B-0092 · lu : backlog@03c36788 · ref : J-2026-12-01-U

Un commit de `.github/workflows/classes.yml` : les tables Syzygy à 3, 4
et 5 pièces, téléchargées une fois, leurs empreintes vérifiées, gardées
dans le cache de GitHub, et données par `SyzygyPath` à chaque moteur qui
déclare cette option, une entrée du workflow pour jouer sans ;
`tools/README.md` le dit. Puis l'étalonnage Texel contre akimbo, sans les
tables et avec, l'attendu écrit avant (D-0049), quand le balayage de
mutation laisse la place.

## Fait quand

- [x] un essai de la chaîne montre Texel et Stockfish 19 qui sondent les tables (`tbhits` non nul), et le résumé dit qui les a reçues — runs 46614469348 et 46615337024 (J-2026-12-01-P)
- [x] l'étalonnage Texel contre akimbo est relevé sans les tables et avec, et l'écart à la liste de chacun est nommé — biais −15 ± 33 sans, −29 ± 36 avec, A − B +14 ± 46 (J-2026-12-01-U)
