<!-- socle: couche=backlog zone=publique -->
# T-0200 — Apprendre au pilote SPSA à lire le gradient d'une campagne, par les produits croisés de ses manches

> statut : ouvert · origine : J-2026-12-28-U · besoin : B-0173 · lu : backlog@f53b9c42

Le pilote (`tools/src/bin/spsa.rs`) ne rend qu'un `θ` ; rien ne dit si la campagne montait encore. `tools/attic/revue7-gradient-spsa.patch` le lit après coup, par les produits croisés des déplacements entre manches, dont le bruit s'annule ; `simu.py` l'éprouve sur des campagnes au vrai gain connu. Le porter dans le pilote : à la dernière manche, le gain lu, son intervalle et le gradient de chaque grandeur, depuis les états des manches.

## Fait quand

- [ ] sur une campagne simulée au gradient connu, la lecture le retrouve dans son intervalle ; sur du bruit seul, elle rend zéro dans le sien
- [ ] les cinq campagnes jouées relues redonnent les gains de J-2026-12-28-R
- [ ] le skill `mener-une-campagne-spsa` dit de la relever
