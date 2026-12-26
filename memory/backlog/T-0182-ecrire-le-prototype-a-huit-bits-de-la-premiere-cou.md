<!-- socle: couche=backlog zone=publique -->
# T-0182 — Écrire le prototype à huit bits de la première couche dense et mesurer n10r16h512l contre le réseau qui joue, au rejeu

> statut : ouvert · origine : J-2026-12-26-AG · besoin : B-0165 · lu : backlog@069df116

Sans entraînement : le réseau est dans `reseaux/`. Les poids de la première couche se requantifient de l'`i16` à × 512 vers l'`i8` à × 64, bornés à ±127 ; l'écart à l'entraîneur se mesure et
se dit, sans changer le critère d'ADR-0048 : c'est un prototype. Skill `mesurer-l-inference`, l'attendu écrit avant. La source : `src/nnue/forward/vectorized.rs` et `src/nnue/simd/avx2.rs` de Reckless, `940746c`.
Le SIMD à la main ne sort pas de l'exception d'ADR-0039 : confronté à la version scalaire, l'arbre identique entre elles.

## Fait quand

- [ ] le produit `u8` × `i8` par quatre, l'entrée creuse par groupes de quatre, confrontés à leur version scalaire
- [ ] la permutation des neurones, et la part de groupes nuls avant et après
- [ ] le rapport de vitesse au réseau qui joue, levier par levier, au journal, et la suite qu'il décide
