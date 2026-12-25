<!-- socle: couche=backlog zone=publique -->
# T-0158 — Contrôler la pendule de T-0149 à 30+0,3 et sans incrément sur le moteur du jour, puis l'entrer dans les défauts

> statut : fait · origine : J-2026-12-25-A · besoin : B-0131 · lu : backlog@e4861541 · ref : J-2026-12-25-U

T-0149 est adoptée à `8+0,08`, +5,23 ± 2,50 Elo : l'horizon de quinze coups, l'incrément entier, la dure à quatre budgets et jamais plus de
la moitié de la pendule, sans contrôle annoncé. Avant d'entrer, elle se contrôle à une cadence plus longue, et là où il n'y a pas
d'incrément, sur le `main` au réseau n10r16h512g (attendus et critères : J-2026-12-25-B).

Elle entre par les défauts des quatre `reglage!` d'`engine/src/search.rs`, avec leurs commentaires et ceux de `time_budget_ms` et de
`deadlines_ms`. Trois tests changent de valeur attendue, `le_budget_dhorloge_est_exact`,
`les_echeances_laissent_finir_une_iteration_entamee` et `a_lapproche_dun_controle_la_dure_laisse_leur_part_aux_coups_suivants` : une
demande à Théo. L'arbre au banc ne change pas.

## Fait quand

- [x] les deux contrôles relevés, à `30+0,3` et à `12+0`, et ce que chacun décide, au journal (J-2026-12-25-P, J-2026-12-25-Q)
- [x] la pendule entrée dans les défauts sous la forme que les contrôles laissent, `tools/verify.sh` vert, la demande sur les trois tests validée
- [x] F-0010 porte la pendule neuve, sa mesure et son prochain test
