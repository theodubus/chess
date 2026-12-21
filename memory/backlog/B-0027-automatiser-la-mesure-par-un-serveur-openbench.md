<!-- socle: couche=backlog zone=publique -->
# B-0027 — Automatiser la mesure par un serveur OpenBench

> statut : ouvert · origine : D-0004 · après : B-0017, D-0096 · lu : backlog@2e196a1d · réserve : un outil de mesure, hors des jalons de force : son déclencheur, la première campagne SPSA, a tourné sans lui sur `spsa.yml` (L-0017), la seconde aussi (L-0032) ; son serveur reviendrait à Théo ; proposé à l'abandon par D-0096, déclencheur : sa réponse · trié : L-0056

Un serveur OpenBench enchaîne les matchs, les tests séquentiels et SPSA
sans relève à la main ; Théo en a validé l'approche le 29 oct. 2026, le
serveur sur son mini-PC, les clients sur les runners. Son déclencheur
devient « après la première campagne SPSA » : hypothèse de l'agent validée par Théo le 12 nov. 2026 (D-0004), notée « supposée ». Le serveur,
son adresse publique et sa sauvegarde reviennent à Théo ; l'agent
prépare le reste.

## Satisfait quand

- [ ] ce qui revient à Théo est posé en sujets à son nom, avec leur mode d'emploi
- [ ] le moteur se construit comme OpenBench l'attend
- [ ] un test séquentiel est joué de bout en bout sans relève à la main
