<!-- socle: couche=backlog zone=publique -->
# T-0215 — Composer la triple extension, le papillon par cases attaquées et l'historique de pions, mesurer leur groupe, puis le faire entrer

> statut : fait · origine : J-2026-12-30-T · besoin : B-0160 · lu : backlog@b6ae205b · ref : J-2026-12-31-U

Trois formes ont gagné contre la même base : la triple extension singulière (T-0178), le papillon par cases attaquées (T-0171) et l'historique de pions (T-0172). Elles se composent, se mesurent ensemble contre `main`, puis entrent d'un coup ; l'écran, l'attendu et le critère : J-2026-12-30-V.

La triple et le papillon ont passé leur contrôle à `60+0,6` (J-2026-12-30-T, J-2026-12-31-A) ; le groupe, à +15, a passé le sien, +8,82 ± 4,97 (J-2026-12-31-I). **Il est entré** ; reste le balayage de mutation.

**Fait à l'entrée**, de la revue : une assertion sur l'historique de pions des fils auxiliaires après `ucinewgame`, et les cases attaquées calculées une seule fois par nœud de quiescence en échec, qui en fait trois calculs sur dix. L'arbre ne bouge pas.

## Fait quand

- [x] le groupe mesuré contre `main` à `8+0,08`, son verdict au journal contre son attendu (J-2026-12-31-D : +15,09 ± 2,55)
- [x] s'il gagne, il est dans `main` : la référence du banc, la table de l'attic, F-0010, puis le balayage de mutation (J-2026-12-31-U)
- [x] sinon, la raison, et ce qui entre seul : sans objet, il gagne
