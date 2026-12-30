<!-- socle: couche=backlog zone=publique -->
# T-0197 — Écrire le θ prolongé en un seul réglage, borné aux plages, et le mettre en match, puis à 60+0,6 s'il gagne

> statut : fait · origine : J-2026-12-28-U · besoin : B-0173 · lu : backlog@f53b9c42 · ref : J-2026-12-30-C

Un réglage qui pose les trente-six valeurs à la compilation, sur le modèle d'`ELARGIE_THETA` (J-2026-12-27-D), dans un commit révoqué aussitôt ; éteint, `main` au nœud près. Les déplacements se relisent aux journaux « Agréger » des dix premières manches, de 51971905331 à la dixième, que GitHub garde quatre-vingt-dix jours ; l'outil de lecture : `tools/attic/revue7-gradient-spsa.patch`. Chaque valeur se borne à la plage de la campagne et aux invariants d'`AGENTS.md` ; un déplacement que la seconde moitié contredit se dit, il ne se trie pas après coup.

Le match en deux temps (ADR-0054, ADR-0056), puis huit jobs à `60+0,6` s'il gagne (ADR-0055).

## Fait quand

- [x] le candidat écrit, l'arbre de `main` au nœud près une fois éteint, sa rustine à l'attic
- [x] son match dans la file, l'attendu, le critère et la puissance au journal avant le premier job
- [x] son verdict, et son entrée ou sa raison de ne pas entrer : −3,43 ± 3,63 à six jobs, il n'entre pas (J-2026-12-30-C)

**Écrit le 28 déc.** (J-2026-12-28-X) : `tools/attic/t0197-theta-prolonge.patch`, éteint au nœud près ; commit `4fc1b76e`, révoqué aussitôt, son match au quatrième rang de la file neuve (J-2026-12-28-AA).
