<!-- socle: couche=backlog zone=publique -->
# L-0057 — Lot B-0108 : la table dans la quiescence rebâtie sur le pat, et son match

> statut : fait · origine : J-2026-12-22-B · après : T-0097 · lu : backlog@752c8343 · utilisation-début : 3 % @ 2026-12-22T07:20:00Z, 19 % @ 2026-12-28T14:00:00Z · ref : J-2026-12-22-I · utilisation-fin : 44 % @ 2026-12-22T12:00:00Z, 52 % @ 2026-12-27T20:00:00Z

T-0097 seule, ouverte par le verdict de T-0095 (J-2026-12-22-B) après
la clôture de L-0055 : elle forme donc un lot neuf. Le candidat de
B-0108 rebâti sur la base qui porte le pat de la quiescence, commité
puis révoqué aussitôt, le nombre de nœuds du banc recopié (D-0095),
puis son match de quatre jobs à `8+0,08` contre son parent et son
verdict. Il touche `engine/src/search.rs`, `engine/src/tt.rs`, les deux
références du banc et la table de l'attic, le temps du commit
candidat ; le journal, le chantier actif et l'attic ensuite. Seul : le
lot de T-0090 (B-0132), un outil sans rapport avec ces fichiers, suit
pendant le match.

## Revues

### Passe 1 — 2026-12-22

Commits : 0a5ad57..bea1d35

Relue sans contexte (Claude Opus 5.5, ~186 000 jetons, 50 appels, 15 min) : aucun bloquant, rien pour le backlog, cinq constats écartés (J-2026-12-22-C).

- Ouvre : rien
