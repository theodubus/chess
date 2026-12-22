<!-- socle: couche=backlog zone=publique -->
# L-0055 — Lot B-0108 : le match de la table de transposition dans la quiescence, sur n10r16h512e

> statut : fait · origine : J-2026-12-21-AG · après : T-0095 · lu : backlog@6bed68cd · utilisation-début : 12 % @ 2026-12-22T01:30:00Z, 12 % @ 2026-12-28T14:00:00Z · ref : J-2026-12-22-B · utilisation-fin : 3 % @ 2026-12-22T07:20:00Z, 19 % @ 2026-12-28T14:00:00Z

T-0095 seule, ouverte pendant L-0054 par la clôture de son écran
(J-2026-12-21-AB) : elle rejoint donc un lot neuf, pas celui en cours.
Le candidat de l'écran (`tools/attic/b0108-table-quiescence.patch`),
commité puis révoqué aussitôt sur la base où n10r16h512e vient d'entrer
(`11b85b4`), le nombre de nœuds du banc recopié (D-0095), relu sans
contexte, puis son match de quatre jobs à `8+0,08` et son verdict. Il
touche `engine/src/search.rs`, `engine/src/tt.rs`, les deux références
du banc et la table de l'attic, le temps du commit candidat ; le
journal et le chantier actif ensuite.

## Revues

### Passe 1 — 2026-12-21

Commits : 11b85b45..c05e15c4

Relue sans contexte sur `11b85b45..bd5185a7`, le candidat bâti dans une copie jetable, que `e9f8f4b` reprend au commentaire de `score_move` près (Claude Opus 5.5) : aucun bloquant, six constats écartés (J-2026-12-21-AG).

- Ouvre : rien
