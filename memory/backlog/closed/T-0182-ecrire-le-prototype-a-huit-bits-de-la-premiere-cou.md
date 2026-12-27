<!-- socle: couche=backlog zone=publique -->
# T-0182 — Écrire le prototype à huit bits de la première couche dense et mesurer n10r16h512l contre le réseau qui joue, au rejeu

> statut : fait · origine : J-2026-12-26-AG · besoin : B-0165 · lu : backlog@069df116 · ref : J-2026-12-27-AF

Sans entraînement : le réseau est dans `reseaux/`. Les poids de la première couche se requantifient de l'`i16` à × 512 vers l'`i8` à × 64, bornés à ±127 ; l'écart à l'entraîneur se mesure et
se dit, sans changer le critère d'ADR-0048 : c'est un prototype. Skill `mesurer-l-inference`, l'attendu écrit avant. La source : `src/nnue/forward/vectorized.rs` et `src/nnue/simd/avx2.rs` de Reckless, `940746c`.
Le SIMD à la main ne sort pas de l'exception d'ADR-0039 : confronté à la version scalaire, l'arbre identique entre elles.

**Les commits de mesure** embarquent chacun un réseau : la table de `le_reseau_embarque_evalue_comme_son_entraineur` suit celui-ci, par la règle de D-0039.

## Fait quand

- [x] le produit `u8` × `i8` par quatre, l'entrée creuse par groupes de quatre, confrontés à leur version scalaire (J-2026-12-26-AK)
- [x] la permutation des neurones, et la part de groupes nuls avant et après (J-2026-12-26-AK)
- [x] le rapport de vitesse au réseau qui joue, levier par levier, au journal, et la suite qu'il décide : × 0,88, le match (J-2026-12-26-AK, J-2026-12-26-AL)
- [x] ses deux matchs contre n10r16h512 relevés, et la règle de J-2026-12-26-AL appliquée — à `8+0,08`, +2,03 ± 2,70 (J-2026-12-27-T) ; à `60+0,6`, +3,42 ± 5,34 (J-2026-12-27-AF)
