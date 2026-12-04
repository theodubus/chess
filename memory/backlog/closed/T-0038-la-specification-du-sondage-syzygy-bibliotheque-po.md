<!-- socle: couche=backlog zone=publique -->
# T-0038 — La spécification du sondage Syzygy : bibliothèque, points de sondage, option SyzygyPath, tests et mesure, puis ses tâches d'implémentation

> statut : fait · origine : J-2026-12-04-F · besoin : B-0058 · lu : backlog@c6a3ce6c · utilisation-début : 1 %, 10 % · ref : J-2026-12-04-J

Le premier pas du lot de B-0058, que son tri (L-0021) range dans un lot à
lui, sur le moteur : sa conception n'est pas tranchée, et elle s'écrit
avant tout code. Un commit de la mémoire, sans code : la spécification
dans B-0058 ou dans une décision qu'il cite, et les tâches qui en
sortent.

Ce qu'elle tranche, chaque choix avec sa raison et ce qu'il coûte : la
bibliothèque de sondage, lue à son source et à sa licence au regard de
l'AGPL et de l'interdit d'`unsafe` hors du SIMD (ADR-0039), et le passage
d'un plateau de `cozy-chess` au sien (ADR-0008) ; où l'on sonde (racine,
recherche, quiescence), à quelles conditions (nombre de pièces, coup qui
remet la règle des cinquante coups à zéro), et comment le score sondé
entre dans la table et la fenêtre sans contredire les invariants de mat ;
l'option UCI `SyzygyPath` et ce que fait le moteur sans tables ; le
déterminisme, à un fil ; les tests, et d'où viennent les tables qu'ils
lisent ; la mesure, par le banc de `classes.yml` qui donne déjà les
tables (B-0092), contre notre jumeau sans tables.

## Fait quand

- [x] la spécification de B-0058 est écrite, chaque choix avec sa raison, et cite ce qu'elle a lu de la bibliothèque retenue
- [x] les tâches d'implémentation et de mesure de B-0058 sont ouvertes, chacune avec son « Fait quand »
