<!-- socle: couche=backlog zone=publique -->
# B-0118 — Mesurer l'optimisme et l'échelle matérielle de l'évaluation

> statut : ouvert · origine : J-2026-12-14-J · lu : backlog@2ea3edd0 · réserve : relevé T-0063 (J-2026-12-14-J) : changer l'échelle de l'évaluation déplace le facteur des marges (F-0008), à resonder ; marge incertaine ; son déclencheur, le verdict de B-0112, est passé ; il attend la réponse de Théo sur le gel de JA-0009 (J-2026-12-25-AV) · trié : L-0084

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

- [ ] l'optimisme et l'échelle matérielle, après la sonde des marges : passé à l'écran (skill `passer-a-l-ecran`), l'attendu écrit avant
- [ ] ce que l'écran désigne parmi l'optimisme et l'échelle matérielle, après la sonde des marges : son verdict à `8+0,08`, au journal
