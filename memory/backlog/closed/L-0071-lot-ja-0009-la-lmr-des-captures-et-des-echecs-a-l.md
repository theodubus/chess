<!-- socle: couche=backlog zone=publique -->
# L-0071 — Lot JA-0009 : la LMR des captures et des échecs, à l'écran pendant que les runners jouent

> statut : fait · origine : J-2026-12-23-AT · après : T-0134 · lu : backlog@6fc74d82 · utilisation-début : 65 % @ 2026-12-23T22:10:00Z, 21 % @ 2026-12-28T02:00:00Z · ref : J-2026-12-27-B · utilisation-fin : 13 % @ 2026-12-27T14:00:00Z, 59 % @ 2026-12-28T14:00:00Z

L'écran de B-0116, la plus grosse marge de recherche du relevé et la moins sûre, se calcule
dans le conteneur : il avance pendant que les runners jouent les candidats de L-0069 et de
L-0070, pour environ une journée. Il touche `engine/src/search.rs` dans une sonde qui ne
fusionne pas ; un candidat éventuel passe derrière eux dans la file. `coupures`, dernier
match de B-0111 que B-0116 attend, se relève pendant l'écran : gagnante, elle change la base
d'un candidat, pas la lecture de l'écran.
