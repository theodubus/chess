<!-- socle: couche=backlog zone=publique -->
# L-0089 — Lot JA-0009 : le réseau de base de D-0116 en match, et les facteurs de la pendule simulés puis mis en réglages

> statut : fait · origine : J-2026-12-26-E · lu : backlog@f310327a · utilisation-début : 19 % @ 2026-12-26T05:00:00Z, 77 % @ 2026-12-28T02:00:00Z · ref : J-2026-12-27-M · utilisation-fin : inconnue

Deux travaux qui remplissent la file avant le 28 déc. (J-2026-12-26-C), l'un pendant que l'autre attend un conteneur au calme.

- **Le réseau de base**, premier tiers de T-0164 : relevé, sondé, son candidat commité puis révoqué, son match en tête de la file. T-0164 reste ouverte pour le large et
  les sorties, et n'est donc pas dans l'`après`.
- **T-0125**, la pendule : la stabilité du score, la part des nœuds du meilleur coup et la chute du score, simulées sur la pendule enchaînée, puis écrites en réglages
  éteints dans `engine/src/search.rs`, et mises en match selon la règle de J-2026-12-26-F.

**T-0125 est passée à L-0097** (J-2026-12-27-M) : son code est écrit, elle n'attend plus que des verdicts.
