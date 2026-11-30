<!-- socle: couche=backlog zone=publique -->
# T-0020 — Les nouveaux adversaires dans classes.yml, Stockfish 19, l'étalonnage et seize parties par job ; leurs essais de construction

> statut : fait · origine : J-2026-11-30-R · besoin : B-0088 · lu : backlog@aa9ba43b · utilisation-début : 1 %, 11 % · ref : J-2026-11-30-U

Dans `.github/workflows/classes.yml` : deux ou trois adversaires notés
de ~3 440 à ~3 490 sur la liste 40/15 (candidats vérifiés le 30 nov.
par `git ls-remote`, chacun avec un tag à la version notée : Black
Marlin `9.0` 3 485, Texel `1.12` 3 480, akimbo `v1.0.0` 3 473, Altair
`v7.0.0` 3 473, Carp `v3.0.0` 3 452, Willow `4.0` 3 443), Stockfish 19
(3 628) comme ancre du haut, chacun à son tag et son SHA vérifié ; un
mode où deux adversaires notés jouent l'un contre l'autre, pour
l'étalonnage (Mr Bob contre Demolito d'abord) ; `parties` à 16 par
défaut. Les notes : `memory/archives/ccrl-4015-open-source-1cpu-2026-11-27.txt`.
Puis un essai de construction par nouvel adversaire et pour le mode
d'étalonnage, à cadence courte, quelques parties, comme le 9 nov.
(J-2026-11-18-AE) : **aucune mesure** (D-0042). Les essais finissent
avant 1 h, heure de Paris, où part le balayage de mutation, ou restent
à cinq jobs à la fois avec lui.

## Fait quand

- [x] chaque nouvel adversaire est construit à son tag, son SHA vérifié, et joue sans anomalie dans un essai de la chaîne
- [x] le mode d'étalonnage joue deux adversaires notés l'un contre l'autre dans un essai de la chaîne
- [x] `tools/README.md` (« Situer le moteur ») et le skill `situer-le-moteur` nomment les nouveaux adversaires et le mode d'étalonnage
- [x] Stockfish bridé est sorti de la routine « situer après chaque réseau » (D-0043) : le skill `situer-le-moteur`, le skill `embarquer-un-reseau` et `tools/README.md` le disent ; `.github/workflows/force.yml` reste, comme outil
