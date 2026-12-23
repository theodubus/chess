<!-- socle: couche=backlog zone=publique -->
# T-0137 — Écranter à la profondeur jouée les formes du remplacement en table que T-0123 n'a pas mesurées, puis mesurer la meilleure

> statut : ouvert · origine : J-2026-12-23-BE · besoin : B-0154 · lu : backlog@63d7339c

Les formes de B-0154, posées sur `tools/attic/t0123-sonde-table.patch`, qui porte déjà `regle`, `coup` et
leur somme : y ajouter la borne exacte et la marge en paramètre, relire Stockfish 19 et Obsidian à
leur source, puis rejouer à la profondeur 16 sur le corpus de T-0134. **Une seule forme part en
match**, choisie avant ; derrière les candidats de la file, sur la base que leurs verdicts laissent.

## Fait quand

- [x] l'arbre de chaque forme à la profondeur 16, au journal, contre un attendu écrit avant (J-2026-12-23-BK)
- [ ] la forme retenue commitée puis révoquée, et son verdict à `8+0,08`, ou la fermeture par la règle
