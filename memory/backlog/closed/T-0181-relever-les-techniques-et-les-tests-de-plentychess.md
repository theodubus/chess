<!-- socle: couche=backlog zone=publique -->
# T-0181 — Relever les techniques et les tests de PlentyChess, Stormphrax, Integral, Alexandria, Halogen et Caissa, au source, à un commit épinglé

> statut : fait · origine : J-2026-12-26-Y · besoin : B-0164 · après : T-0183 · lu : backlog@2f397c4e · ref : J-2026-12-26-BA

Lecture seule. Pour chacun : la recherche, l'ordre des coups, les historiques, la pendule, et les tests que ses commits ou son serveur de tests rapportent. Un moteur dont le dépôt ne
se lit pas se dit, et se remplace. À lire d'abord, pour ne pas refaire : `tools/attic/README.md` et les relevés J-2026-12-14-J et J-2026-12-14-P.

**D'autres questions à leur poser** (J-2026-12-26-AG) : ce qu'ils tirent des données de Leela, des tables de finales et des échecs en quiescence, écartés ici.

**Et celle des menaces** (D-0123, J-2026-12-26-Z), en partie répondue (J-2026-12-26-AD) : ceux qui ont des entrées de menaces, comment les tiennent-ils à jour, et à quel prix ? Notre prototype coûte × 1,773,
× 1,47 au mieux (B-0117).

**Elle n'attend plus T-0180 ni T-0137** (J-2026-12-26-AX) : leurs matchs jouent seuls, plus aucune idée écrite n'attend de code, et la file se vide vers le 30 déc.

## Fait quand

- [x] un tableau au journal, une ligne par technique que nous n'avons pas : le moteur, le commit, son test et sa cadence, ce que nous en avons déjà mesuré
- [x] les formes retenues au backlog, à leur rang, leur attendu écrit : T-0186, T-0187, T-0188 (J-2026-12-26-BA, J-2026-12-26-BB)
