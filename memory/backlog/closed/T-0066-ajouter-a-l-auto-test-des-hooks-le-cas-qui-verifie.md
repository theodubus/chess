<!-- socle: couche=backlog zone=publique -->
# T-0066 — Ajouter à l'auto-test des hooks le cas qui vérifie la déclaration du hook d'attente

> statut : fait · origine : J-2026-12-15-C · besoin : B-0107 · après : T-0065 · lu : backlog@dbc97f89 · ref : J-2026-12-15-H

Un commit, après celui de Théo (T-0065) : dans `tools/verify-hooks.sh`,
le cas « avant chaque outil Bash, le refus d'une attente », sur le
modèle de « avant chaque outil, le refus du SHA » (la commande
cherchée dans toute la liste `PreToolUse`, jamais à une place), le
compte des cas attendus relevé ; le rapport de trace du hook d'attente
passe du « il ne tire qu'une fois déclaré » au compte de ses
déclenchements. Avant, le cas rougirait l'auto-test en attendant Théo
(D-0074).

## Fait quand

- [x] l'auto-test exige la déclaration du hook d'attente et passe sur la branche qui porte le commit de Théo, et `tools/verify.sh` passe
- [x] une ligne « PreToolUse attente » est dans `.claude/hooks-fired.log` d'une session qui a tourné après la déclaration, relevée au journal
