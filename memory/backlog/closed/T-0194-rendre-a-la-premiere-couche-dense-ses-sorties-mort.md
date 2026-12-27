<!-- socle: couche=backlog zone=publique -->
# T-0194 — Rendre à la première couche dense ses sorties mortes, 47 sur 128 dans n10r16h512l, par une double activation, avant d'entraîner un réseau à couches

> statut : fait · origine : J-2026-12-27-Y · besoin : B-0165 · lu : backlog@9462cb17 · ref : ce commit

Une sortie de la première couche dense sous zéro partout ne reçoit plus de gradient par `SCReLU`, et la décroissance des poids l'efface : n10r16h512l en a perdu 47 sur 128, jusqu'à onze sur seize, et 29 sur 256 à la deuxième couche. **Le réseau à couches du match joue donc
avec un tiers de couche en moins**, et le suivant le ferait aussi.

**Le remède de `examples/advanced` de bullet**, et de Stockfish : la deuxième couche lit la sortie ET son carré, bornés chacun à `[0, 1]`. Le carré d'une valeur négative est positif : son gradient la ramène. La deuxième couche a alors deux fois plus d'entrées, 32 au lieu de 16.
La troisième couche garde `SCReLU` : la changer aussi mêlerait deux effets.

**À écrire** : `Layers` dit laquelle des deux activations un réseau emploie ; le moteur, en Rust ordinaire et en AVX2 ; l'entraîneur, ses deux graphes ; la taille du fichier. n10r16h512l se lit toujours. **Sans carte**, rien ne dira le gain : le temps se mesure, et l'essai de la séance
comptera les sorties mortes, `poids.py` de `tools/attic/t0193-chronometrage.patch`.

## Fait quand

- [x] le moteur lit et calcule un réseau à double activation, l'AVX2 confronté à la définition au bit près, un réseau de l'ancienne forme lu comme avant
- [x] le graphe de l'entraîneur confronté au moteur dans cette forme, avec et sans menaces, et une sortie négative partout y reçoit un gradient
- [x] son temps par nœud contre la forme d'avant, au rejeu, au journal (J-2026-12-27-AA)
