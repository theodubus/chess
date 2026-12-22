<!-- socle: couche=backlog zone=publique -->
# T-0116 — Faire voir les scripts Python de tools/ au contrôle des dispositifs documentés, sans y ramasser ceux d'une rustine

> statut : fait · origine : J-2026-12-22-BC · besoin : B-0081 · lu : backlog@41e52cac · ref : J-2026-12-22-BD

`.py` ajouté aux extensions que `dispositifs()` cherche dans `tools/`
(`engine/tests/outillage_documente.rs`), et `candidat-reseau.py` aux
attendus de `le_controle_voit_les_dispositifs_quil_doit_voir`. Les scripts
qu'une rustine de l'attic apporte vivent dans des sous-dossiers, que le
parcours, un seul niveau, ne lit pas : à constater.

## Fait quand

- [x] retirer d'une copie toute mention d'un script Python de `tools/` fait échouer le contrôle, et la remettre le fait passer, constaté
