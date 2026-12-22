<!-- socle: couche=backlog zone=publique -->
# T-0092 — Corriger le pat manqué par la quiescence : les tests qui échouent sur l'ancien code, les pats comptés sur un journal de parties, le match au critère écrit avant

> statut : fait · origine : J-2026-12-21-V · besoin : B-0121 · lu : backlog@202ea4b1 · ref : J-2026-12-21-AK

Le correctif de B-0121, aux quatre conditions de Stockfish 19
(`qsearch`, étape 9) : hors échec, sans capture rendue, la quiescence
teste le pat quand le camp au trait n'a ni pièce hors pions et roi, ni
avance de pion d'une case, que le dernier coup a pris une pièce, et
qu'aucun coup n'est légal. Sa preuve est celle d'un correctif de règle
(« Ce qui compte comme preuve ») ; les positions de ses tests exécutées
avant d'y entrer. Il change l'arbre : la référence du banc et le
plafond de mutation se relisent.

## Fait quand

- [x] des tests qui échouent sur l'ancien code et passent sur le nouveau, chacun avec son témoin (`f9d3d65`, J-2026-12-21-W)
- [x] les pats manqués comptés sur un journal de parties, avec ce qu'ils changent au coup rendu (J-2026-12-21-X, J-2026-12-21-Y)
- [x] le match à `8+0,08` lancé, son critère et sa puissance écrits avant ; son verdict au journal (J-2026-12-21-X, J-2026-12-21-AK)
