<!-- socle: couche=backlog zone=publique -->
# L-0020 — Lot — la vitesse de nos constructions des adversaires mesurée contre leurs binaires officiels

> statut : fait · origine : J-2026-12-03-P · après : L-0019, T-0034 · lu : backlog@5e71dd8b · utilisation-début : 1 %, 22 % · ref : ce commit · utilisation-fin : 42 %, 28 %

Le premier lot de B-0095 dans JA-0008 : T-0034 seule, la mesure de la
vitesse de notre construction d'un adversaire contre les binaires Linux
que son auteur publie au tag que la CCRL a noté, sans jouer
(J-2026-12-03-J). Il touche `.github/workflows/classes.yml`, un binaire
de mesure dans `tools/src/bin/`, `tools/Cargo.toml`, `tools/README.md`
et la mémoire ; ses preuves sont des runs de `classes.yml`. T-0035, le
relevé des huit adversaires, le suit dans un lot à lui, sur les mêmes
fichiers. Son `après` nomme L-0019, le dernier lot clos.

## Revues

### Passe 1 — 2026-12-03

Commits : a9cd79c..c91f3b5

- Bloquant : aucun
- Ouvre : rien — les deux constats « pour le backlog », vus sur les runs réels (`go movetime` que Mr Bob et Willow ne tiennent pas ; un témoin manqué annoncé comme banc biaisé, job vert), sont corrigés dans le lot (J-2026-12-03-R)
