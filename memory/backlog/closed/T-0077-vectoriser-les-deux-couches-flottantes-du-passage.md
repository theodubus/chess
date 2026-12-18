<!-- socle: couche=backlog zone=publique -->
# T-0077 — Vectoriser les deux couches flottantes du passage avant, dans un ordre fixe pour tous les binaires

> statut : fait · origine : J-2026-12-16-P · besoin : B-0021 · après : T-0071 · lu : backlog@c7d6642b · ref : J-2026-12-18-J

Ouverte par la règle écrite avant le rejeu de T-0071 (J-2026-12-16-O) :
les couches flottantes portent 36 % du passage avant creux, au moins
le tiers (J-2026-12-16-P), soit 167 à 207 ns par évaluation sur le
conteneur. Elles restent scalaires (`vmulss`, `vaddss`), en chaînes
dépendantes, l'ordre des sommes étant fixe. Les vectoriser, c'est
choisir un ordre de sommation qui se vectorise — huit sommes partielles
par sortie, par exemple, réunies dans un ordre écrit —, le même sur
tous les binaires, x86-64, AVX2, Windows et Mac (ADR-0031), sans
`mul_add` (`AGENTS.md`, « Invariants du moteur »). L'ordre change
l'arrondi : la sortie n'est plus celle d'aujourd'hui au bit près, donc
un autre arbre pour un réseau à couches. Aucun réseau à couches ne joue
encore : c'est le moment de le choisir, avant le match de n10r16h512l.

**La part est un majorant** : mesurée sur les accumulateurs du réseau
qui joue, à 94,5 % d'activations nulles, où la première couche creuse
coûte au plus bas. Sur n10r16h512l, la part se remesure d'abord, par la
sonde `tools/attic/t0071-sonde-creux.patch` portée sur son réseau ; si
elle y tombe sous le tiers, la tâche se close sans code, la mesure au
journal.

## Fait quand

- [x] la part des couches flottantes dans le passage avant creux, remesurée sur n10r16h512l, au journal (J-2026-12-18-J : 27 %)
- [x] sans objet, la part sous le tiers (J-2026-12-18-J) — si elle reste au moins le tiers : un test confronte la sortie vectorisée à une référence en `f64` à une tolérance écrite, et `tools/binaires.sh` rend la même empreinte sur les quatre systèmes ; le temps au rejeu, contre l'ordre scalaire, au journal ; entré seulement s'il rend du temps
