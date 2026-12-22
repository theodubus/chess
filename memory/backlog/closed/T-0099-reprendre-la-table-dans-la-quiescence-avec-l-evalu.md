<!-- socle: couche=backlog zone=publique -->
# T-0099 — Reprendre la table dans la quiescence avec l'évaluation brute rangée dans l'entrée : son temps au rejeu, puis son match sur des parties neuves

> statut : fait · origine : J-2026-12-22-I · besoin : B-0108 · lu : backlog@a18c1368 · ref : J-2026-12-22-AP

Le candidat de B-0108 (`d0dfebf`) a manqué son critère sur la base qui
porte le pat, +2,23 ± 2,94 Elo, les quatre jobs se contredisant
(J-2026-12-22-I), après +7,38 ± 2,92 sans lui (J-2026-12-22-B). **Il ne
se remesure pas tel quel** ; ce qui change est le mécanisme de B-0054 :
l'évaluation brute du réseau rangée dans les quatorze bits libres du
mot de données (50 à 63 ; ± 8 191, zéro pour « aucune »), relue quand la
clé concorde — la même que celle qu'on recalculerait, donc le même
arbre, et la dernière couche du réseau épargnée. Le prototype :
`tools/attic/b0054-eval-en-table.patch`, sur `d0dfebf`.

**À trancher en l'écrivant** : une évaluation rangée appartient à son
réseau. Changer `EvalFile` en cours de session doit vider la table, ou
ne plus lire ces évaluations ; un test le garde, et un autre confronte
chaque évaluation relue à celle que rend le réseau.

**L'ordre** : le rejeu d'abord (skill `mesurer-l-inference`), contre
`d0dfebf`, la puissance écrite avant (F-0021) ; s'il ne rend pas de
temps, la table dans la quiescence n'a pas de fait neuf et B-0108 se
clôt sur J-2026-12-22-I. S'il en rend, le match contre `main`, au
critère d'une technique ajoutée lu **sur ses seules parties neuves** ;
sa longueur se fixe après T-0100, qui dit si les ± mis en commun sont
trop étroits.

## Fait quand

- [x] le temps de l'évaluation rangée dans la table, à arbre identique, mesuré au rejeu contre `d0dfebf`, la puissance écrite avant : × 0,967 (J-2026-12-22-K)
- [x] s'il est démontré : le candidat commité et révoqué, ses tests, et le verdict de son match à `8+0,08` sur des parties neuves, au critère écrit avant ; sinon B-0108 et B-0054 clos sur leurs mesures : +11,38 ± 2,60, entré (J-2026-12-22-AP)
