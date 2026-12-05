<!-- socle: couche=backlog zone=publique -->
# L-0028 — Lot L-0028 : le sondage Syzygy mesuré — son mécanisme en vraies parties (T-0042), puis son match (T-0043)

> statut : fait · origine : J-2026-12-05-A · après : L-0027, T-0042, T-0043 · lu : backlog@b897d4ec · utilisation-début : 1 %, 49 % · ref : J-2026-12-05-F · utilisation-fin : 27 %, 56 %

Les deux mesures du sondage Syzygy de `18d13ba` (ADR-0047, point 8),
qui servent B-0058 : T-0042, le mécanisme en vraies parties, dont les
nombres dimensionnent T-0043, le match du même commit avec les tables
contre lui-même sans. Elles touchent `.github/workflows/match.yml` (la
sonde d'un candidat qui porte son lecteur), `tools/README.md`,
`tools/attic/` (la rustine de mesure et son registre) et la mémoire ;
rien dans `engine/` sur la branche. Le verdict de T-0043 tombe après
les jobs, ~6 h de runner : il revient à la session qui reprendra.

## Revues

### Passe 1 — 2026-12-05

Commits : 45589bd..0290e8e

- Bloquant : la case du rejeu de T-0042 cochée sur les grandeurs de la partie ; celles du rejeu recopiées au journal (J-2026-12-05-F)
- Ouvre : rien
