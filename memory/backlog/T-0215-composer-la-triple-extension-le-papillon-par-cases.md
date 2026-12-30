<!-- socle: couche=backlog zone=publique -->
# T-0215 — Composer la triple extension, le papillon par cases attaquées et l'historique de pions, mesurer leur groupe, puis le faire entrer

> statut : ouvert · origine : J-2026-12-30-T · besoin : B-0160 · lu : backlog@b6ae205b

Trois formes ont gagné contre la même base : la triple extension singulière (T-0178), le papillon par cases attaquées (T-0171) et l'historique de pions (T-0172). Elles se composent, se mesurent ensemble contre `main`, puis entrent d'un coup ; l'écran, l'attendu et le critère : J-2026-12-30-V.

La triple a passé son contrôle à `60+0,6` ; le papillon joue le sien, et n'entre que s'il le passe.

**À l'entrée**, de la revue : une assertion sur l'historique de pions des fils auxiliaires après `ucinewgame`, et les cases attaquées calculées une seule fois par nœud de quiescence en échec, qui en fait trois calculs sur dix. L'arbre ne bouge pas.

## Fait quand

- [ ] le groupe mesuré contre `main` à `8+0,08`, son verdict au journal contre son attendu
- [ ] s'il gagne, il est dans `main` : la référence du banc, la table de l'attic, F-0010, puis le balayage de mutation
- [ ] sinon, la raison, et ce qui entre seul
