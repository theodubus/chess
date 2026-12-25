<!-- socle: couche=backlog zone=publique -->
# T-0165 — Poser les seaux de sortie d'un réseau candidat par tools/candidat-reseau.py

> statut : fait · origine : J-2026-12-25-Y · besoin : B-0022 · lu : backlog@2aabb1f1 · ref : ce commit

Le troisième réseau de D-0116 a seize seaux de sortie. L'outil sait poser une largeur, des seaux de roi et des couches, pas eux : sans
l'option, ce réseau ne deviendrait pas un candidat.

L'option s'appelle `seaux_sortie`, et non `sorties` : le test de T-0037 prend `sorties=16` pour exemple d'une option inconnue, et ce qu'il
attend ne change pas.

## Fait quand

- [x] `seaux_sortie=N` change la seule ligne d'`ARCH`, de 1 à 32, depuis la valeur en place, et refuse le reste avant d'écrire, un test à l'appui
