<!-- socle: couche=decisions zone=publique -->
# ADR-0061 — La table des menaces du moteur a une place par couple de pièces et par couple de cases, quatre sur cinq vides (corrige ADR-0057 sur ce point)

> statut : acceptée · date : 2026-12-30 · ref : ADR-0057@231f69da, ADR-0036@4ed19145, T-0209@9dddb481, B-0175@60d403c6, J-2026-12-30-N@28062f04 · lu : decisions@b83227a2

## Contexte

ADR-0057@231f69da avait écarté une table de poids par couple de pièces, « à reprendre si un tel réseau s'embarque » : × 0,977 du temps, contre cinq fois plus de mémoire. Depuis, le premier réseau à menaces a battu sa base de +11,63 Elo à `8+0,08` et de +22,27 à `60+0,6`, en payant × 1,44 du temps par nœud : un tel réseau est désormais en passe de jouer, et son temps est ce qui lui coûte le plus.

De tous les leviers de ce temps essayés à arbre identique (J-2026-12-30-N@28062f04), c'est le seul qui rende : × 0,98 au conteneur, quatre fois de suite, puis × 0,980 en moyenne sur quatre runners, de × 0,976 à × 0,985 contre leur témoin (J-2026-12-30-X@a6c270d8).

## Décision

**La table du moteur a 4 096 lignes par couple de pièces** qui se menace, une par case de départ et d'arrivée (`threats::place`). L'adresse d'une menace est le rang de son couple suivi de ses douze bits de cases, sans la marche ni le compte de bits que demandait le numéro serré.

- **Le fichier et l'entraîneur ne changent pas** : le numéro serré (`threats::row`) reste celui du réseau écrit ; `threat_rows` range les lignes à leur place au chargement.
- **Quatre places sur cinq restent vides**, et c'est voulu : 126 Mo au lieu de 23 à 384 unités, 168 au lieu de 31 à 512, par processus et non par fil.
- Le reste d'ADR-0057 tient.

**Écartés**, chacun chronométré par-dessus elle et sans gain : apparier chaque ligne ajoutée à une ligne retirée, dériver sans branche, précharger les lignes avant la mise à jour des pièces, des listes de seize places. `pext` rendait un demi pour cent de plus, dans le bruit, et ralentirait beaucoup les processeurs AMD d'avant 2020.

## Conséquences

- **Rien pour le moteur d'aujourd'hui** : son réseau n'a pas de menaces, et le binaire n'en porte ni le code ni la table.
- **Ce qui le garde** : `chaque_menace_a_une_place_a_elle_dans_la_table`, qui confronte la place lue par la recherche au numéro de l'entraîneur, et les tests d'ADR-0057.
- **À l'embarquement d'un réseau à menaces**, la mémoire se regarde là où elle est comptée : la version web, dont le module porte la table, et les matchs, où deux moteurs par partie la prennent chacun.
- Le défaire : `Threat::row` rend de nouveau `row`, et `threat_rows` range les lignes par numéro. L'arbre ne bouge pas.
