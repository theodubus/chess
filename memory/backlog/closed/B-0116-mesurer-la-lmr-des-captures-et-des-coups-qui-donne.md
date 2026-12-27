<!-- socle: couche=backlog zone=publique -->
# B-0116 — Mesurer la LMR des captures et des coups qui donnent échec

> statut : fait · origine : J-2026-12-14-J · lu : backlog@2ea3edd0 · après : B-0111 · ref : J-2026-12-27-B

Relevé de T-0063 (J-2026-12-14-J). Le moteur ne réduit jamais une
capture ni un coup qui donne échec — un invariant écrit d'`AGENTS.md`
(« une réduction de coup tardif se rattrape toujours »), sa raison : ces
coups sont forcés ou trompeurs à faible profondeur. Stockfish 19 (`sf_19`, commit `edb0d9db6731`) les réduit
(`src/search.cpp`, étape 18 : tout coup au-delà du premier, à la
profondeur 2 et plus), la note d'une capture tenant à la victime et à
l'historique des captures (`statScore`).

**Attendu**, inférence de confiance très faible : +2 à +10 Elo, ou une
perte ; c'est la plus grosse marge de recherche du relevé, et la moins
sûre. **Coût** : ~20 lignes ; l'invariant se rouvre par la mesure, une
ADR le récrit s'il tombe ; la forme de Stockfish attend un historique des
captures (B-0056), la forme sans lui (la victime seule) peut se mesurer
d'abord.

**Complément de T-0064** (J-2026-12-14-P) : hors LMR, la recherche
pleine réduite d'un ou deux plis quand la réduction attendue est forte
(Reckless `c50b0e8`, « 2.76 +- 2.00 » à `8.0+0.08s`), forme que
Stockfish 19 porte aussi ; elle touche le même invariant.

## Satisfait quand

- [x] la LMR des captures, puis celle des échecs : passé à l'écran (skill `passer-a-l-ecran`), l'attendu écrit avant
- [x] ce que l'écran désigne parmi la LMR des captures, puis celle des échecs : son verdict à `8+0,08`, au journal (J-2026-12-26-O, J-2026-12-26-AB, J-2026-12-27-B)
