<!-- socle: couche=backlog zone=publique -->
# T-0115 — Compter les mutants de tools/, puis trancher s'il entre au balayage de mutation, en tout ou en partie, et l'écrire où la raison d'avant est fausse

> statut : fait · origine : J-2026-12-22-BC · besoin : B-0080 · lu : backlog@41e52cac · ref : J-2026-12-22-BH

`cargo mutants --list` sur `tools/`, fichier par fichier ; la durée d'un
job estimée par F-0019 ; ce que les tests de la crate couvrent. Puis le
choix, écrit avec sa raison dans `tools/README.md`, « Tests de mutation »,
et dans le commentaire de `.github/workflows/mutation.yml`, qui portent
tous deux une raison périmée.

## Fait quand

- [x] le nombre de mutants par fichier au journal, et le choix avec sa raison
- [x] `tools/README.md` et le commentaire de `mutation.yml` disent ce choix ; si un fichier entre, son plafond est mesuré et le contrôle de couverture le garde
