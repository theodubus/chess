<!-- socle: couche=backlog zone=publique -->
# T-0183 — Écrire le second prototype du réseau à menaces, avec les leviers de Stockfish et de Reckless, à 384 puis 256 unités

> statut : ouvert · origine : J-2026-12-26-AF · après : T-0182 · besoin : B-0117 · lu : backlog@069df116

Le second prototype de B-0117, sans entraînement, à poids tirés au sort ou nuls comme le premier (`tools/attic/b0117-menaces-poids-nuls.patch`), que D-0125 fait passer devant la lecture des autres
moteurs et devant B-0028. Les leviers, relevés en J-2026-12-26-AD : sans menace sur le roi ni par lui, un seul accumulateur, la dérivation par rayons en AVX2 (Reckless `45d9cc5` et `a244f68`), la
dérivation paresseuse, les découvertes par la pièce qui bouge écartées.

**Le seuil, écrit avant : × 1,40 du temps du réseau qui joue, au même arbre.** Dessous, l'agent propose à Théo de l'entraîner ; au-dessus, B-0117 se referme.

## Fait quand

- [ ] chaque levier mesuré au rejeu, à 384 puis 256 unités, l'attendu écrit avant
- [ ] le meilleur total contre × 1,40, et la suite : la proposition à Théo, ou la fermeture
