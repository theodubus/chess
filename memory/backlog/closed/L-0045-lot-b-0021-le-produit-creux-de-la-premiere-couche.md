<!-- socle: couche=backlog zone=publique -->
# L-0045 — Lot B-0021 : le produit creux de la première couche dense, et le partage du passage avant

> statut : fait · origine : J-2026-12-16-N · après : T-0071 · lu : backlog@783cb56e · utilisation-début : 21 % @ 2026-12-16T20:00:00Z, 77 % @ 2026-12-21T14:00:00Z · ref : J-2026-12-18-E · utilisation-fin : 21 % @ 2026-12-18T08:20:00Z, 17 % @ 2026-12-20T20:00:00Z

La seule tâche prête hors de L-0044 dans JA-0004 : T-0071, que la séance
C5 attend avant le match de son réseau à couches (J-2026-12-15-W : sans
produit creux, +169 % par nœud). Elle touche `engine/src/nnue.rs` (le
passage avant de `Dense` et ses tests), une variante de la sonde
`tools/attic/c5-sonde-couches.patch` qui partage le passage avant entre
la première couche et les deux suivantes, et le journal. Le temps sur le
réseau à couches de C5 se mesure à son arrivée sur `reseau/c5` : le lot
reste ouvert jusque-là, et le code n'entre dans `main` que s'il rend du
temps.

## Revues

### Passe 1 — 2026-12-16

Commits : 8716a4cc..1543d593

- Bloquant : poussé sur la branche de la pull request 403, le produit creux entrerait dans `main` à sa fusion, avant sa mesure sur n10r16h512l ; sorti du chemin qui joue, sous `cfg(test)` (J-2026-12-16-P)
- Ouvre : rien

### Passe 2 — 2026-12-18

Commits : 6894be27..b9c6af07

- Relue par l'agent lui-même (lot de moins de 150 lignes, sans garde-fou) : aucun constat
- Ouvre : rien
