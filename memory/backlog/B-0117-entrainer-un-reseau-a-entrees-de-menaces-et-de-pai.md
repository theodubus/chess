<!-- socle: couche=backlog zone=publique -->
# B-0117 — Entraîner un réseau à entrées de menaces et de paires de pions

> statut : ouvert · origine : J-2026-12-14-J · après : B-0024 · lu : backlog@2ea3edd0 · ref : D-0080, D-0099, D-0133, J-2026-12-22-Q

Relevé de T-0063 (J-2026-12-14-J). Le réseau qui joue lit 768 entrées
par seau de roi (F-0007). Stockfish 19 (`sf_19`, commit `edb0d9db6731`) y ajoute deux jeux : **les menaces**
(`src/nnue/features/full_threats.h`, 59 808 entrées : la pièce qui
attaque, sa case, la case attaquée, la pièce attaquée) et **les paires
de pions** sur trois colonnes (`pp_3wide.h`), à côté de HalfKAv2_hm.
bullet `10e7e82`, l'entraîneur épinglé, sait les entraîner en entrée sur
mesure : `examples/advanced/inputs.rs` (`Threats`, `PawnPawnInputs`) et
`main.rs`, trois étapes d'entraînement.

**Attendu**, inférence de confiance très faible : +10 à +40 Elo — le
plus grand gain possible du relevé, des gains publiés par d'autres
moteurs, non vérifiés. **Coût**, le plus haut du relevé : tenir les
menaces à jour à chaque coup dans le moteur (une pièce qui bouge change
ses attaques, et celles des pièces qu'elle masque ou démasque), leur
confrontation à l'entraîneur comme celle de `nnue::feature` ; un
nouveau programme d'entraînement ; une séance de la carte de Théo ; un
réseau plus lent par nœud. Après B-0021, arrêté depuis (D-0093).

**Sorti de la réserve par D-0080** (Théo, 15 déc.) : dans JA-0004,
après les couches cachées (B-0021) et les données neuves (B-0024),
avant la largeur (B-0022). Le niveau du moteur tient surtout au réseau,
et c'est le plus grand gain possible du relevé.

**En réserve par D-0099** (Théo, 22 déc.) : le coût mesuré d'abord
(T-0101, `tools/attic/b0117-menaces-poids-nuls.patch`), aucun réseau
entraîné. Sous × 1,25, l'équilibre tomberait à +26 à +35 Elo.

**Un fait neuf, le 26 déc.** (J-2026-12-26-AD) : Reckless, en Rust, à dix blocs de roi, a gagné +53,39 ± 2,35 à nœuds égaux et +4 à +7 à temps égal, l'accumulateur ramené de 1 024 à
384 unités. L'attendu ci-dessus était trop bas, et le seuil de × 1,25 trop dur : ~× 1,40. Six leviers de temps, absents de notre prototype, y sont relevés. La suite : un second prototype,
sans entraînement, à 384 puis 256 unités.

**Son rang, le 26 déc.** (D-0125) : le second prototype, T-0183, avant la lecture de B-0164 et avant B-0028 ; sans entraînement jusque-là.

**Le second prototype** (J-2026-12-26-AN) : × 1,21 du temps par nœud à 256 unités, × 1,38 à 384, sous le seuil. La proposition d'entraînement vient avec le verdict des couches (T-0184).

**Sorti de la réserve par D-0133** (Théo, 28 déc.) : la séance suivante de la carte, un réseau à menaces sans couches contre n10r16h512g400, se prépare sans attendre de verdict (T-0199).

**Le premier réseau, le 30 déc.** : n10r16h384mg400, +11,63 ± 2,80 à `8+0,08` contre la même recette à 512 unités sans menaces, en payant × 1,44 du temps par nœud (J-2026-12-30-K). La suite : T-0210, T-0211, et le temps, B-0175.

**Embarqué le 31 déc.** (J-2026-12-31-H) : +4,59 ± 2,76 contre n10r16h512g, à deux fois moins de superlots que lui. Son jumeau à 512 unités s'entraîne (T-0212) ; les paires de pions restent à faire.

**Les paires de pions, avant l'entraînement long** (J-2026-12-31-Q) : lire d'abord ce que d'autres moteurs en publient, puis mesurer leur temps par nœud sans entraînement ; un réseau ne se propose que si le gain à nœuds égaux dépasse ce que ce temps coûte à l'étalon.

## Satisfait quand

- [ ] le réseau à entrées de menaces, puis celui à paires de pions : entraîné, confronté à son entraîneur, l'attendu écrit avant
- [ ] chacun mesuré contre le réseau qui joue (skill `embarquer-un-reseau`), son verdict au journal
