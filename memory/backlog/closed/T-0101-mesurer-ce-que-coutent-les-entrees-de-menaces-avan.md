<!-- socle: couche=backlog zone=publique -->
# T-0101 — Mesurer ce que coûtent les entrées de menaces avant la carte : la dérivation d'un coup, un réseau à poids de menaces nuls au même arbre, le rejeu

> statut : fait · origine : J-2026-12-22-M · besoin : B-0117 · lu : backlog@aec401dd · ref : J-2026-12-22-Q

Avant de prendre la carte de Théo un jour entier, savoir ce que
l'inférence perdrait : un réseau à couches a été entraîné d'abord et a
perdu −65,9 Elo par sa seule lenteur (B-0021). Le livrable : un prototype
gardé en rustine à l'attic, jamais fusionné, et son temps.

1. **La sonde** : dans l'arbre de la recherche au réseau, combien
   d'entrées de menaces et de paires de pions un coup change, combien
   sont actives, et quelle part des accumulateurs dérivés sert.
2. **Le prototype** : les entrées de bullet et de Stockfish 19, la
   dérivation d'un coup confrontée au recalcul, un accumulateur de
   menaces à côté de celui des pièces, des poids `i8`, **tous nuls** :
   la même évaluation, donc le même arbre, et le rejeu mesure le coût
   exact. La table s'écrit page par page, sans quoi le noyau en partage
   une seule et le rejeu ne verrait aucun défaut de cache.
3. **Le seuil** : ce que le réseau devrait gagner à nœuds égaux pour
   rendre ce temps, contre l'attendu de B-0117, +10 à +40.

## Fait quand

- [x] la sonde relevée sur de vraies parties, son attendu écrit avant (J-2026-12-22-Q)
- [x] la dérivation confrontée au recalcul sur des parties entières, roques, prises en passant et promotions compris, à poids tirés au sort aussi
- [x] le temps du prototype contre la base au même arbre, avec un témoin (× 1,773), et la décision qui en sort : ne pas entraîner, la mise en réserve à demander à Théo (J-2026-12-22-Q)
