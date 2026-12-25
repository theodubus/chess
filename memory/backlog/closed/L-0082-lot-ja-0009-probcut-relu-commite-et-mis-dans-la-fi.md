<!-- socle: couche=backlog zone=publique -->
# L-0082 — Lot JA-0009 : ProbCut relu, commité et mis dans la file des matchs

> statut : fait · origine : J-2026-12-25-AI · après : T-0154 · lu : backlog@009ae562 · utilisation-début : 76 % @ 2026-12-25T10:50:00Z, 42 % @ 2026-12-28T14:00:00Z · ref : J-2026-12-25-AM · utilisation-fin : 90 % @ 2026-12-25T10:50:00Z, 44 % @ 2026-12-28T14:00:00Z

T-0154, ce qui en reste : le candidat ProbCut, `tools/attic/t0154-probcut.patch`, relu par un relecteur sans contexte, commité puis révoqué
d'un seul push, et son match, écrit en J-2026-12-25-AH, mis dans `tools/file-des-matchs.toml` derrière T-0162. Il touche
`engine/src/search.rs` et ses nombres du banc. Le stock, T-0167, part ensuite de la même base.

## Revues

### Passe 1 — 2026-12-25

Commits : c1f4eb89..a9a84e94
- Ouvre : T-0168
