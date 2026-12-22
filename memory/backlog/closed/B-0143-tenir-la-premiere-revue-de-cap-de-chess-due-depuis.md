<!-- socle: couche=backlog zone=publique -->
# B-0143 — Tenir la première revue de cap de chess, due depuis la mise à jour du socle du 21 déc., sur la validation de Théo

> statut : fait · origine : J-2026-12-21-L · lu : backlog@202ea4b1 · réserve : attend la validation de Théo, qui l'a demandée pour cette revue-ci (J-2026-12-21-L), et les entrées de l'adaptateur qu'il déclarera (J-2026-12-21-P) · trié : L-0053 · ref : B-0135, B-0136, J-2026-12-21-P, J-2026-12-21-T

La mise à jour du socle du 21 déc. 2026 apporte la revue de cap (note
2026-12-20-h, skill `socle-direction-review`) : tous les cinq lots
clos, un relecteur sans contexte juge si l'effort va vers le but écrit
du projet. chess n'en ayant tenu aucune, ses 52 lots clos comptent, et
l'état la dit due dès la mise à jour. **Théo a demandé que celle-ci
attende sa validation** (J-2026-12-21-L) : elle ne se tient pas
d'office à la clôture de L-0053. Les suivantes, elles, suivent le
rythme du socle sans attente.

Le dossier de fond de chess (B-0135) et la grille des moteurs plus forts
(B-0136) ne sont pas faits : la revue se tiendrait sur le seul dossier
du socle. C'est à dire à Théo quand on lui demande sa validation.

**Théo, le 21 déc.** (J-2026-12-21-P) : l'agent lui propose une ou deux
entrées `[[direction_review.inputs]]` pour l'adaptateur, tirées des
mesures existantes, et **ne tient pas la revue avant qu'il les ait
déclarées**. L'adaptateur est un fichier protégé : lui seul l'écrit. Les
deux entrées proposées, éprouvées hors de l'adaptateur, sont au journal
(J-2026-12-21-P).

## Satisfait quand

- [x] Théo a déclaré ses entrées de la revue de cap dans `.socle/adapter.toml`, et `socle direction` les imprime sans entrée mal formée (`07a71f7`, D-0092, J-2026-12-21-Q)
- [x] Théo a validé la tenue de cette revue, sa réponse consignée au journal (J-2026-12-21-S)
- [x] la revue tenue par le skill `socle-direction-review`, son entrée au journal portant le champ `revue-de-cap` (J-2026-12-21-T)
