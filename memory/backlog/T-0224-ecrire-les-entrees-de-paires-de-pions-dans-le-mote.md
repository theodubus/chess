<!-- socle: couche=backlog zone=publique -->
# T-0224 — Écrire les entrées de paires de pions dans le moteur et l'entraîneur, à côté des menaces, et en mesurer le temps à poids nuls

> statut : ouvert · origine : J-2027-01-02-G · besoin : B-0117 · lu : backlog@ccf8ed19

Les paires de pions de Caissa (`df8ad50` : une entrée par paire de pions de toutes couleurs, même colonne ou voisines, 4 560, à la place des menaces de pion à pion) à côté des menaces du réseau qui joue, dans le moteur (`engine/src/nnue.rs`) et l'entraîneur (`tools/nnue-train`), une seule définition pour les deux (ADR-0057). Le prototype `tools/attic/b0117-sonde-menaces.patch` en avait déjà compté les changements par coup. Caissa convertit l'ancien réseau sans perte : y chercher de quoi partir du nôtre.

Puis le temps par nœud, à arbre identique, au rejeu (skill `mesurer-l-inference`), le seuil écrit avant.

## Fait quand

- [ ] le réseau qui joue converti au nouveau format évalue comme avant, sur le corpus du rejeu
- [ ] son temps par nœud au journal, contre un attendu et un seuil écrits avant
- [ ] sous le seuil, la séance proposée à Théo ; au-dessus, la raison écrite de ne pas la faire
