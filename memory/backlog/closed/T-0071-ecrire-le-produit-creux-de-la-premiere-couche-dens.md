<!-- socle: couche=backlog zone=publique -->
# T-0071 — Écrire le produit creux de la première couche dense, confronté en test au produit dense

> statut : fait · origine : J-2026-12-15-M · besoin : B-0021 · après : T-0068 · lu : backlog@b72ce88b · ref : J-2026-12-18-E

Le produit creux de Stockfish 19 (`nnz_helper.h`) : la première couche
dense ne lit que les activations non nulles. Le produit entier étant
exact, l'arbre ne change pas. Confronté en test au produit dense, sur
des réseaux tirés et sur des positions variées ; mesuré au rejeu sur le
réseau que la séance C5 rendra, avant son match (B-0021).

**D'abord, le partage** (J-2026-12-15-W) : le passage avant dense seul coûte
de 1 565 à 1 635 ns par évaluation, +178 % par nœud (+169 % net du
produit de sortie qu'il remplace) ; la part de la première couche et
celle des deux couches flottantes n'y sont pas séparées. Une variante
de `tools/attic/c5-sonde-couches.patch` qui s'arrête après la première
couche les sépare au rejeu ; si les couches flottantes portent une part
notable, leur vectorisation, en un ordre fixe pour tous les binaires,
rejoint ce chantier.

## Fait quand

- [x] un test confronte le produit creux au produit dense, évaluation par évaluation, au bit près (`le_produit_creux_rend_le_produit_dense_au_bit_pres`)
- [x] le temps au rejeu sur le réseau à couches de C5, contre le produit dense, au journal ; entré seulement s'il rend du temps (J-2026-12-17-Y, J-2026-12-18-E)
