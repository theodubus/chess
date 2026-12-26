<!-- socle: couche=backlog zone=publique -->
# T-0183 — Écrire le second prototype du réseau à menaces, avec les leviers de Stockfish et de Reckless, à 384 puis 256 unités

> statut : fait · origine : J-2026-12-26-AF · besoin : B-0117 · lu : backlog@069df116 · ref : J-2026-12-26-AN

Le second prototype de B-0117, sans entraînement, à poids tirés au sort ou nuls comme le premier (`tools/attic/b0117-menaces-poids-nuls.patch`), que D-0125 fait passer devant la lecture des autres
moteurs et devant B-0028. Les leviers, relevés en J-2026-12-26-AD : sans menace sur le roi ni par lui, un seul accumulateur, la dérivation par rayons en AVX2 (Reckless `45d9cc5` et `a244f68`), la
dérivation paresseuse, les découvertes par la pièce qui bouge écartées.

**Le seuil, écrit avant : × 1,40 du temps du réseau qui joue, au même arbre.** Dessous, l'agent propose à Théo de l'entraîner ; au-dessus, B-0117 se referme.

## Fait quand

- [x] chaque levier mesuré au rejeu, à 384 puis 256 unités, l'attendu écrit avant (J-2026-12-26-AM, J-2026-12-26-AN)
- [x] le meilleur total contre × 1,40, et la suite : × 1,21 à 256, × 1,38 à 384 ; la proposition à Théo, jointe à celle des couches (T-0184)
