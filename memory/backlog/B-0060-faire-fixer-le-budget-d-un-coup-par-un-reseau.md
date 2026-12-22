<!-- socle: couche=backlog zone=publique -->
# B-0060 — Faire fixer le budget d'un coup par un réseau

> statut : ouvert · origine : J-2026-11-17-AF · priorité : basse · lu : backlog@c40befb4 · réserve : retenue, priorité basse : la conduite du temps compte dans la force visée (C-0019@4263f5d2), et son premier geste, la sonde d'allocation rejouée, ne coûte qu'un rejeu ; déclencheur : le verdict de B-0131 (JA-0005), la pendule mesurée selon la cadence · trié : L-0056 · ref : J-2026-12-21-AL

**Retenue au tri de B-0065** (T-0094, J-2026-12-21-AL) : retenue, priorité basse : la conduite du temps compte dans la force visée (C-0019@4263f5d2), et son premier geste, la sonde d'allocation rejouée, ne coûte qu'un rejeu ; déclencheur : le verdict de B-0131 (JA-0005), la pendule mesurée selon la cadence.

Un réseau qui fixe le budget d'un coup selon la pendule et la position :
question de Théo, 6 oct. 2026. Avis de l'agent, pas une décision : petit
à `8+0,08`. L'écran du 24 sept. a trouvé le signal dans la dynamique de
la recherche (la stabilité du coup), pas dans la position. Le geste
d'abord : rejouer la sonde d'allocation
(`tools/attic/c24-sonde-allocation.patch`) sur le moteur d'aujourd'hui,
et chiffrer le plafond.

## Satisfait quand

- [ ] l'agent a décidé de la tester ou de l'abandonner, marge contre coût (D-0021)
- [ ] si testée : le plafond chiffré par la sonde, et la suite décidée sur ce chiffre
