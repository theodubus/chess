<!-- socle: couche=backlog zone=publique -->
# L-0051 — Lot B-0140 : les deux couches flottantes vectorisées, au bit près puis dans un ordre neuf

> statut : fait · origine : J-2026-12-19-B · après : T-0087 · lu : backlog@e09690e1 · utilisation-début : 9 % @ 2026-12-19T17:10:00Z, 45 % @ 2026-12-20T20:00:00Z · ref : J-2026-12-19-I · utilisation-fin : 68 % @ 2026-12-19T17:10:00Z, 52 % @ 2026-12-20T20:00:00Z

T-0087 seule, le second levier de B-0140 : les deux couches flottantes
du passage avant d'un réseau à couches (`Dense::hidden_layers`,
`engine/src/nnue.rs`). En deux temps, chacun mesuré au rejeu (skill
`mesurer-l-inference`) sur le candidat de n10r16h512l : **A**, la
couche 2 vectorisée entre ses sorties, chacune sommée dans l'ordre
d'aujourd'hui — le même arrondi, donc le même arbre, confronté en test
à la somme séquentielle au bit près ; **B**, s'il reste à prendre, la
couche 3 dans un ordre neuf et fixe, qui change l'arrondi et l'arbre
d'un réseau à couches, confrontée à une référence en `f64` et à la même
empreinte sur les quatre systèmes. Il touche `engine/src/nnue.rs`, ses
tests, le journal et le chantier actif.

## Revues

### Passe 1 — 2026-12-19

Commits : b7e34b7..3f473d4
- Bloquant : l'empreinte des quatre systèmes ne voit pas les couches denses, aucun réseau à couches n'étant embarqué ; la case 2 de T-0087 se coche bornée, avec la preuve locale x86-64 contre x86-64-v3 au réseau à couches
- Bloquant : B contredit l'invariant d'`AGENTS.md` (« jamais de somme réordonnée ») tant qu'une ADR ne le précise pas, ou que B n'est pas révoqué ; l'invariant vient d'`AGENTS.md`, pas d'ADR-0048
- Ouvre : B-0141
