<!-- socle: couche=backlog zone=publique -->
# T-0193 — Porter sur le code du jour l'inférence à huit bits des couches, avec et sans menaces, et apprendre son format à l'entraîneur

> statut : fait · origine : J-2026-12-27-X · besoin : B-0165 · lu : backlog@7f088f1b · ref : ce commit

Le candidat de T-0182, `tools/attic/t0182-huit-bits.patch`, commit `e7ed62c4`, tient son temps à `8+0,08` (J-2026-12-27-T) mais ne s'applique plus : les menaces (T-0191) ont déplacé `Network::evaluate`. Et l'entraîneur écrit la première couche dense en
`i16` à × 512 (ADR-0048), jamais en huit bits. **Le format se choisit avant d'entraîner** : une borne sur les poids, comme `L1_RANGE` de `examples/advanced` de bullet, ou des arrondis calés après coup, comme n10r16h512lo. Une décision amende alors ADR-0048.

**Si le match long de T-0182 finit à zéro ou dessous**, s'arrêter là et poser la question à Théo, comme le dit sa règle (J-2026-12-26-AL).

## Fait quand

- [x] le moteur lit un réseau à couches à huit bits, avec et sans menaces, l'AVX2 confronté au scalaire au bit près (ADR-0058)
- [x] le graphe de l'entraîneur, calculé sur le processeur, confronté au moteur dans ce format (`tools/nnue-train/src/threats.rs` en donne la méthode)
- [x] le temps par nœud des formes de T-0184 contre `main` : les couches à 512, les menaces et les couches à 256 et 384 unités (J-2026-12-27-Y)
