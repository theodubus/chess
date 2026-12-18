<!-- socle: couche=backlog zone=publique -->
# L-0048 — Lot B-0021 : n10r16h512l jusqu'à ses deux matchs — la part des flottantes, le candidat, les marges, temps égal et compensé

> statut : fait · origine : J-2026-12-18-G · après : T-0077, T-0075, T-0085, T-0082, T-0081 · lu : backlog@d1819456 · utilisation-début : 37 % @ 2026-12-18T08:20:00Z, 19 % @ 2026-12-20T20:00:00Z · ref : J-2026-12-18-Y · utilisation-fin : 11 % @ 2026-12-18T20:20:00Z, 31 % @ 2026-12-20T20:00:00Z

Ce qui reste à B-0021 dans JA-0004 : mener n10r16h512l, le réseau à
couches 16 et 32, jusqu'au verdict de ses deux matchs contre le réseau
qui joue. Dans l'ordre : T-0077, la part des couches flottantes du
passage creux remesurée sur lui au rejeu, qui décide si le code qui
jouera les vectorise ; T-0075, l'option `couches=` de
`tools/candidat-reseau.py` et son test ; T-0082, le candidat au code de
`main`, sa sonde des marges, le crible de mutation et le match à temps
égal ; T-0081, le handicap mesuré au rejeu (`--nps`) sur le candidat,
puis le match à temps compensé. Les mesures du conteneur — deux rejeux,
la sonde des marges — passent l'une après l'autre, rien d'autre ne
tournant ; les matchs partagent avec les vagues de B-0024 le plafond de
seize travaux (D-0004). Il touche `engine/src/nnue.rs` si T-0077
vectorise, `tools/candidat-reseau.py` et `engine/tests/candidat_reseau.rs`,
le journal et le chantier actif ; il court sur plusieurs sessions, comme
L-0044.

## Revues

### Passe 1 — 2026-12-18

Commits : 4af4cfea..588bdd3b

- Ouvre : T-0085 (constats 1 et 2, faits dans le lot avant le candidat)
