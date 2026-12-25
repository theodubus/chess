<!-- socle: couche=backlog zone=publique -->
# T-0159 — Aligner les lignes de poids sur les lignes de cache et fondre la mise à jour au compte de pièces, à arbre identique

> statut : fait · origine : J-2026-12-25-G · besoin : B-0157 · lu : backlog@668c2974 · ref : ce commit

Les deux leviers que T-0156 a mesurés au conteneur, × 0,962 du temps ensemble (J-2026-12-25-G), sans `unsafe` :

1. **l'alignement** : `feature_weights` et `output_weights` d'`engine/src/nnue.rs` en lignes alignées sur 64 octets, comme l'est déjà
   `Accumulator` ;
2. **des noyaux par compte** dans `Network::update_side` : une ligne ajoutée et une retirée, une ajoutée et deux retirées, et le chemin
   d'aujourd'hui pour le reste (le roque).

L'arbre ne change pas : ni match, ni référence du banc. Le verdict se rend au rejeu sur les runners (skill `mesurer-l-inference`,
ADR-0036), l'attendu et la règle écrits avant.

## Fait quand

- [x] le même arbre au banc et au réseau, et un test qui confronte chaque noyau au recalcul complet, un coup de chaque compte compris
- [x] le temps rendu sur les runners au journal, contre l'attendu écrit avant ; entré si la règle le dit, sinon sa rustine à l'attic (J-2026-12-25-K)
- [x] le coût des largeurs, relu sur ce code-là, est ce que T-0157 cite (J-2026-12-25-M)
