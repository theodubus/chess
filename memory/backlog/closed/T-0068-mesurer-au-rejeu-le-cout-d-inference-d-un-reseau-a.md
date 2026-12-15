<!-- socle: couche=backlog zone=publique -->
# T-0068 — Mesurer au rejeu le coût d'inférence d'un réseau à couches denses 16 et 32, aux poids tirés

> statut : fait · origine : J-2026-12-15-M · besoin : B-0021 · lu : backlog@b72ce88b · ref : ce commit

Avant de demander la carte (skill `preparer-une-seance`, « une
architecture neuve ») : le temps d'une évaluation au réseau à couches
denses `Layers { l1: 16, l2: 32 }`, aux poids tirés au hasard (graine
fixe) dans les bornes du chargeur, contre le réseau embarqué, par le
rejeu d'un corpus de parties (skill `mesurer-l-inference`), dans un
arbre de travail où `ARCH` porte les couches. Les poids tirés ne
disent pas la part d'entrées nulles d'un vrai réseau : c'est un
majorant du coût sans produit creux (T-0071), pas son coût.

## Fait quand

- [x] le surcoût par évaluation, avec son intervalle, et sa conversion en Elo par F-0015, au journal, l'attendu écrit avant la mesure
- [x] la part d'activations nulles de la première couche dense sur ce réseau tiré, nommée comme ce qu'un vrai réseau ne rendra pas
