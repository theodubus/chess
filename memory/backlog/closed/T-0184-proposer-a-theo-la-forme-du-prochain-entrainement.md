<!-- socle: couche=backlog zone=publique -->
# T-0184 — Proposer à Théo la forme du prochain entraînement : les couches, les menaces, les deux ensemble ou le large, une fois leurs mesures lues

> statut : fait · origine : J-2026-12-26-AL · après : T-0182, T-0183, T-0193, T-0194 · besoin : B-0028 · lu : backlog@209bbf83 · ref : D-0130

Théo ne donne sa carte qu'à une forme choisie, et il préfère qu'on le lui propose d'un coup (C-0028@803f9765). Quatre candidats, que des mesures indépendantes jugent : les couches (T-0182), les
menaces à l'accumulateur rétréci (T-0183), les deux ensemble, comme les moteurs qui en ont tiré le plus, et le large de D-0116 (T-0164). La proposition dit pour chacun son temps mesuré, son gain
attendu avec sa confiance, les heures de carte, ce que le programme d'entraînement ne sait pas encore faire, et n'en recommande qu'un.

**Ce qu'en disent six moteurs de plus** (J-2026-12-26-BA) : tous ont des couches et des menaces ; cinq ont divisé leur accumulateur par deux ou trois pour payer les menaces, puis l'ont rélargi ; les couches
d'Alexandria perdaient à `8+0,08` et gagnaient à `40+0,4`. Et des données de Leela, B-0053.

**Depuis le 27 déc.** : l'entraîneur sait les menaces (J-2026-12-27-V), leur temps est mesuré (J-2026-12-27-U), les couches tiennent à cadence courte (J-2026-12-27-T). À compter dans la séance : un point de sauvegarde à menaces pèse ~320 Mo à 256 unités, ~640 à 512, contre ~118
pour le réseau qui joue (J-2026-12-27-X), et les scripts de séance gardent aujourd'hui de quoi en écrire 6 à 10 Go.

**Le temps de chaque forme à couches**, nœuds par seconde contre `main` (J-2026-12-27-Y) : couches à 512, × 0,88 ; menaces et couches à 256, × 0,75, à 384, × 0,64, à 512, × 0,58. Le format est choisi (ADR-0058) ; le match de T-0182 jouait un réseau dont un tiers de la première
couche est mort, ce que T-0194 corrige.

## Fait quand

- [x] le tableau des quatre formes au journal, chaque chiffre avec sa mesure (J-2026-12-27-AH)
- [x] la demande posée à Théo, ou la raison de n'en poser aucune — D-0130, sans attendre le verdict des seize sorties, qui n'entrent pas dans ce réseau-là (J-2026-12-27-AH)
