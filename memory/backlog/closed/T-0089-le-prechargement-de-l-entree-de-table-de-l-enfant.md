<!-- socle: couche=backlog zone=publique -->
# T-0089 — Le préchargement de l'entrée de table de l'enfant : la variante unsafe et la lecture atomique, au nœud près, mesurées au rejeu

> statut : fait · origine : J-2026-12-14-M · besoin : B-0120 · lu : backlog@7fc149ab · ref : J-2026-12-21-B

B-0120 entier, premier de JA-0009 dans l'ordre de D-0080. Le seau de
table de l'enfant se précharge dès que l'enfant est joué
(`play_unchecked`), avant la dérivation de son accumulateur, pour que la
latence mémoire de la sonde se recouvre avec ce travail. Deux variantes :
- **U** : `_mm_prefetch` sur le seau, dans un bloc `unsafe`, hors du
  module où ADR-0039 confine l'`unsafe` ;
- **S** : une lecture atomique de la première entrée du seau, sans
  `unsafe`, qui touche sa ligne de cache.

Les variantes se mesurent depuis des arbres de travail. Une seule entre,
et seulement si elle rend du temps : U par une ADR qui dit ce qu'elle
change à ADR-0039. Le livrable est le commit de la variante retenue, ou
l'idée close sur sa mesure, ses rustines à l'attic.

## Fait quand

- [x] U et S cherchent le même arbre que la base, au nœud près : le banc, les six positions au réseau et le corpus du rejeu
- [x] leur temps au rejeu, apparié, l'attendu et la puissance écrits avant, au journal
- [x] la variante retenue entre si elle rend du temps, avec l'ADR que demande U ; sinon l'idée est close sur sa mesure, et les deux rustines vont à l'attic
