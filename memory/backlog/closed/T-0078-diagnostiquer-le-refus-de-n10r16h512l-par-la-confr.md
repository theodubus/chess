<!-- socle: couche=backlog zone=publique -->
# T-0078 — Diagnostiquer le refus de n10r16h512l par la confrontation à l'entraîneur : bruit de quantification ou faute, mesuré sur ses poids

> statut : fait · origine : J-2026-12-17-G · besoin : B-0021 · lu : backlog@2eb995ff · ref : ce commit

Le premier réseau à couches entraîné jusqu'au bout, n10r16h512l (C5),
a été refusé par l'étape 3 de `tools/nnue-train` : « le moteur n'évalue
pas comme l'entraîneur » (écart médian au-delà de 15 centièmes ou
maximal au-delà de 50). Son essai court, d'un superlot, avait passé la
même confrontation. Deux causes à départager, chacune avec sa preuve :
le bruit de la quantification (la première couche dense en `i8` à
`× 64`, l'accumulateur à `× 255`), qui grandirait avec les poids au fil
de l'entraînement ; ou une faute de l'inférence du moteur que des poids
petits masquaient. Le livrable : la cause nommée, mesurée couche par
couche sur les poids flottants du réseau (`raw.bin`) contre le réseau
quantifié, puis, selon elle, un correctif avec son test qui échoue sur
le code d'avant, ou une demande à Théo sur le critère de confrontation
des réseaux à couches (politique, point 2 : jamais l'assouplir seul).

Attend les fichiers du réseau refusé, sur la machine de Théo : la table
de la confrontation, au moins, et `quantised.bin`, `raw.bin`,
`log.txt` pour la mesure couche par couche.

## Fait quand

- [x] la table de confrontation du réseau refusé relevée au journal, avec celle de son essai court (J-2026-12-17-J)
- [x] l'évaluation flottante tirée de `raw.bin` retombe sur les valeurs de l'entraîneur de la table, et l'écart du moteur se décompose couche par couche (J-2026-12-17-K)
- [x] la cause écrite au journal ; un correctif livre un test qui échoue sur le code d'avant, ou une demande porte le critère (J-2026-12-17-K, ADR-0048 ; L-0046 en `3adc94c`, `n10r16h512l_requantifie_evalue_comme_son_entraineur`, J-2026-12-17-U)
