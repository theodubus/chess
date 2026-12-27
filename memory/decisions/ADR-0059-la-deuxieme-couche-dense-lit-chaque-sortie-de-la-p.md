<!-- socle: couche=decisions zone=publique -->
# ADR-0059 — La deuxième couche dense lit chaque sortie de la première et son carré, pour qu'aucune ne meure à l'entraînement

> statut : acceptée · date : 2026-12-27 · ref : T-0194@0d84bba5, T-0184@2a0d333e, B-0165@8a8e2089, ADR-0058@b18fc33e, ADR-0049@48d8169c, J-2026-12-27-Y@23c86d3d · lu : decisions@68750039

## Contexte

n10r16h512l, le réseau à couches qui tient son temps à `8+0,08`, a perdu 47 des 128 sorties de sa première couche dense, jusqu'à onze sur seize dans les seaux des positions pleines (J-2026-12-27-Y@23c86d3d). `SCReLU` ne laisse aucun gradient à une sortie négative sur toutes
les positions, et la décroissance des poids l'efface ensuite. Le prochain réseau à couches prendra la carte de Théo pour des heures : sa forme se choisit avant.

## Décision

`Layers::dual` : la deuxième couche lit les seize sorties `x` de la première, puis leurs seize carrés, chacun borné à `[0, 1]`. C'est la double activation de `examples/advanced/main.rs` de bullet `10e7e82`. Le carré d'une sortie négative est positif : son gradient
la ramène. La troisième couche garde `SCReLU`, et l'ordre des sommes celui d'ADR-0049, les carrés après les sorties.

`dual: false` reste lisible : n10r16h512l et son test ne changent pas. **Le prochain réseau à couches se propose à `dual: true`.**

**Écartés** : `CReLU` seul, qui meurt de même ; un biais de départ plus haut, qui retarde la mort sans l'empêcher.

## Conséquences

- **Mesuré** : × 1,003 des nœuds par seconde de la forme simple, de 0,998 à 1,007, sur un réseau de chronométrage : les seize entrées de plus ne coûtent rien de visible (T-0194). **Pas mesuré** : le gain, que seul un entraînement dira.
- **Ce qui le garde** : le calcul confronté à une référence en `f64`, et l'AVX2 à la définition au bit près ; dans `tools/nnue-train`, le moteur au graphe, et un test qui montre le gradient d'une sortie négative, nul par `SCReLU`, non nul ici.
- Un réseau de cette forme a une autre taille de fichier, et le chargeur refuse l'une pour l'autre. Son nom porte `-l16x32d` ; `tools/candidat-reseau.py` la pose par `couches=16x32+carres`.
- Le défaire : `dual: false` au prochain entraînement. Aucun réseau embarqué n'en dépend.
