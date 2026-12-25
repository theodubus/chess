<!-- socle: couche=backlog zone=publique -->
# T-0173 — Ranger les historiques en i16 et relire ce que l'ordre des coups coûte, puis mesurer au rejeu

> statut : fait · origine : D-0119 · besoin : B-0162 · lu : backlog@90415625 · ref : ce commit

1. **Au calme, d'abord** : `tools/attic/cap5-historiques-i16.patch` rejoué au conteneur, sans autre calcul en cours, au protocole du skill
   `mesurer-l-inference`, un témoin à côté.
2. **Le coût, poste par poste** : la note des tranquilles, celle des captures, le tri, la mise à jour des historiques, chacun doublé à arbre identique.
   C'est un coût marginal, donc un minorant (« Pièges de mesure »).
3. **Les leviers que ces chiffres désignent** : la disposition des tables de continuation, le préchargement de leur ligne au coup joué, une seule
   passe de notes. L'attendu s'écrit avant chaque chronomètre.

## Fait quand

- [x] l'arbre identique sur les six positions, au banc et au réseau, pour chaque forme mesurée
- [x] chaque levier a son rapport de temps et son intervalle au journal, l'attendu écrit avant (J-2026-12-25-BI)
- [x] ce qui reste au-dessous de × 1 passe `rejeu.yml` et entre, ou se ferme (J-2026-12-25-BJ)
