<!-- socle: couche=backlog zone=publique -->
# B-0023 — Mesurer l'étiquetage à 1 250 nœuds

> statut : fait · origine : J-2026-11-12-B · après : B-0013 · lu : backlog@cd7dff8a · ref : J-2026-12-14-N

Le budget de l'étiqueteur est passé de 5 000 à 2 500 nœuds le 6 nov. 2026
(+5,77 ± 3,34 à temps de runner égal). Le test suivant, inscrit aux
réglages ouverts du réseau (F-0009) : 1 250 nœuds contre 2 500, à temps de
runner égal, sur des données étiquetées par le réseau embarqué.

## Satisfait quand

- [x] le protocole, l'attendu et le critère sont écrits avant de générer
- [x] les deux jeux de données sont générés (`.github/workflows/nnue-datagen.yml`) et les deux réseaux entraînés
- [x] le verdict est écrit, et le budget des tranches suivantes dit
