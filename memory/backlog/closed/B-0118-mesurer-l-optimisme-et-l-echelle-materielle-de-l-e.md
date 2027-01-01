<!-- socle: couche=backlog zone=publique -->
# B-0118 — Mesurer l'optimisme et l'échelle matérielle de l'évaluation

> statut : fait · origine : J-2026-12-14-J · lu : backlog@2ea3edd0 · ref : J-2027-01-01-B

Relevé de T-0063 (J-2026-12-14-J). Stockfish 19 (`sf_19`, commit `edb0d9db6731`), `src/evaluate.cpp`,
transforme la sortie du réseau avant de la rendre : **l'optimisme**, tiré
du score moyen de la racine (`src/search.cpp`,
`optimism[us] = 114·avg / (|avg| + 85)`), s'y ajoute ; **l'échelle
matérielle** multiplie l'évaluation selon le matériel
(`v = nnue + (nnue·material + optimism·7675) / 91000`). La part de la
« complexité » (`|psqt − positional|`) demande une sortie PSQT que notre
réseau n'a pas ; elle s'écarte. L'amortissement par les cinquante coups,
lui, est mesuré : C50, sans effet.

**Attendu**, inférence de confiance très faible : +0 à +5 Elo. **Coût** :
~30 lignes, hors de `Network::evaluate` pour que la confrontation à
l'entraîneur reste telle quelle ; mais l'échelle de l'évaluation change,
donc son facteur des marges (F-0008) : la sonde (skill
`sonder-les-marges`) se relance avant le match.

**Complément de T-0064** (J-2026-12-14-P) : Obsidian (`v·(230+φ)/330`,
φ = 2P+3C+3F+5T+12D) et Berserk (`v·(128+φ)/128`, sans les pions) ont
l'échelle matérielle sans l'optimisme ; leurs mesures se contredisent
selon la cadence (Obsidian `9603d25`, « 0.75 +- 1.96 » à 30+0,3).

## Satisfait quand

- [x] l'optimisme et l'échelle matérielle, après la sonde des marges : passé à l'écran (skill `passer-a-l-ecran`), l'attendu écrit avant (J-2026-12-26-K, J-2026-12-26-M)
- [x] ce que l'écran désigne parmi l'optimisme et l'échelle matérielle, après la sonde des marges : son verdict à `8+0,08`, au journal : l'échelle, +6,78 ± 2,53 (J-2027-01-01-B), qui entre par T-0220
