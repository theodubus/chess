<!-- socle: couche=backlog zone=publique -->
# L-0021 — Lot L-0021 : le banc de classes.yml au jeu d'instructions de la CCRL, et chaque adversaire à la vitesse de son binaire officiel

> statut : fait · origine : J-2026-12-03-U · après : L-0020, T-0035, T-0036 · lu : backlog@50cdef73 · utilisation-début : 61 %, 30 % · ref : J-2026-12-04-C · utilisation-fin : 32 %, 4 %

Le deuxième lot de B-0095 dans JA-0008. T-0035 lit le relevé de
J-2026-12-03-S, dit ce que vaut « aussi vite » (ADR-0044) et remplace
chaque adversaire trop lent ; T-0036 borne les autres recettes au jeu
d'instructions de la machine de la CCRL. Les deux touchent les mêmes
lignes de `.github/workflows/classes.yml` (la fonction `construire`),
`tools/README.md` et la mémoire, et se prouvent par les mêmes runs
`vitesse` : les mener ensemble évite un second tour de runs et de
relevé.

## Revues

### Passe 1 — 2026-12-03

Commits : 36e9fb4..272e286

- Bloquant : ADR-0044 promettait une mesure de la recette de Demolito que le run `vitesse` ne peut rendre
- Ouvre : rien

### Passe 2 — 2026-12-04

Commits : 272e286..7117db9

- Ouvre : rien
