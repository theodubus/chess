<!-- socle: couche=backlog zone=publique -->
# T-0171 — Écrire en réglages éteints les quatre dernières formes de T-0148 et l'enfant qui réfute au sondage par clés, un seul commit de mesure, puis mettre leurs matchs dans la file

> statut : fait · origine : J-2026-12-25-AD · besoin : B-0160 · lu : backlog@1cac43dd · ref : J-2026-12-25-BC

La suite du stock de T-0167, sur la même base et à la manière de T-0170 : un seul commit de mesure, `main` au nœud près, révoqué aussitôt, et
chaque match le joue contre lui-même, le réglage posé au seul candidat (ADR-0043). Cinq formes :
- les quatre que J-2026-12-25-AD a mises en queue de T-0148 : le multi-cut, le papillon par cases attaquées, l'échec et la fuite dans l'ordre des
  tranquilles ;
- l'enfant qui réfute, que J-2026-12-25-AZ rouvre « par un sondage bon marché, la clé de l'enfant lue par différence » : son seuil se choisit sur
  l'arbre à la profondeur 16 multiplié par le temps de ses sondages à arbre identique, et il ne part que sous × 0,99.

L'échec se lit sans jouer chaque tranquille, et les cases attaquées se calculent une fois par étage de coups, sauf en quiescence sous échec : la sonde
refaisait les deux à chaque coup, un temps que l'écran ne comptait pas. Les verdicts restent à T-0148.

## Fait quand

- [x] chaque forme rend l'arbre de sa variante de la sonde au nœud et au coup près, et toutes éteintes, celui de `main`
- [x] le temps par nœud de chacune mesuré, l'attendu et le critère au journal avant son premier job, `tools/verify.sh` en entier vert, la revue faite
- [x] le commit et sa révocation poussés ensemble, les `[[match]]` en fin de file, dans `main` : à la fusion de la pull request de L-0085
