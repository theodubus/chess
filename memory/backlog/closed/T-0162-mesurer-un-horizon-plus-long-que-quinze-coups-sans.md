<!-- socle: couche=backlog zone=publique -->
# T-0162 — Mesurer un horizon plus long que quinze coups sans incrément, une fois la pendule de T-0149 entrée

> statut : fait · origine : J-2026-12-25-P · besoin : B-0131 · après : T-0158 · lu : backlog@062daaf3 · ref : J-2026-12-25-BN

De douze à quinze coups d'horizon, avec la dure à quatre budgets et le plafond à la moitié de la pendule, le moteur gagne +21,68 ± 4,82 Elo à
`12+0` (J-2026-12-25-P). Rien ne borne l'optimum : Stockfish 19 compte cinquante coups. L'horizon devient un réglage propre à la pendule sans
incrément, et vingt puis vingt-cinq coups se mesurent contre quinze à `12+0`, quatre jobs de 1 400 parties chacun, ± 4,8.

**Le match direct** : vingt-cinq contre vingt, −4,34 ± 4,41 à `12+0`, retenu par son critère à +0,06 près (J-2026-12-25-BE). Réunis, les trois matchs
mettent vingt devant, de +2,7 ± 3,7. Une fois l'horizon entré, un match neuf les départage au meilleur point, écrit d'avance.

## Fait quand

- [x] l'horizon sans incrément réglable à part, la pendule avec incrément inchangée à la milliseconde, un test à l'appui (J-2026-12-25-AA)
- [x] vingt et vingt-cinq coups mesurés à `12+0`, l'attendu et le critère écrits avant, les pertes au temps relevées (J-2026-12-25-AT)
- [x] leur match direct et le contrôle à `60+0` relevés, et l'horizon retenu entré dans les défauts, D-0118 validée (J-2026-12-25-BE, J-2026-12-25-BN)
