<!-- socle: couche=backlog zone=publique -->
# B-0053 — Mêler les données de Leela aux nôtres dans un même entraînement

> statut : ouvert · origine : J-2026-11-17-AF · priorité : basse · lu : backlog@c40befb4 · ref : D-0133, J-2026-12-21-AL

**Retenue au tri de B-0065** (T-0094, J-2026-12-21-AL) : retenue, priorité basse : les données de Leela nourrissent les réseaux des moteurs de tête, et le mélange coûte un réseau de plus dans une séance déjà prévue, `--melange` étant écrit ; l'attendu a baissé avec le réglage fin (−11,42 ± 3,73), qui n'est pas le mélange ; déclencheur : la prochaine séance de JA-0004 qui entraîne depuis zéro (B-0148), où un réseau au mélange s'ajoute à côté du sien.

Entraîner depuis zéro sur nos données et le binpack de Leela Chess Zero
dans le même entraînement (`--melange`, écrit le 19 oct. 2026), admis par
ADR-0030 ; ligne (b) de la file. Théo, 20 oct. : derrière la séance B et
la composition. L'attendu a baissé : le réglage fin sur Leela a régressé
(−11,42 ± 3,73). Les suites que la file lui prévoyait : ses gagnants dans
la composition suivante, une variante d'architecture nourrie du mélange,
d'autres fichiers de Leela que T60 et T74. Un réseau qui en apprend porte
la mention d'attribution du `README.md`.

**Un fait neuf** (J-2026-12-26-BA) : Alexandria, seul des six moteurs lus à s'entraîner sur Leela, tire de BT4 −7,35 ± 4,92 à nœuds égaux, +3,28 ± 2,22 à `8+0,08`, +11,33 ± 4,49 à `40+0,4` ; de plus de
BT4, +17,70 ± 5,81 puis +25,01 ± 6,65. Ce sont d'autres fichiers que T60 et T74, sur un réseau à menaces ; le gain croît avec la cadence, qui est notre cible.

**Avant l'entraînement long, et non après** (D-0133, Théo, 28 déc.) : à la recette de B-0028, tout réseau au mélange coûterait quatre fois plus de carte qu'à 400 superlots. Il passe après les menaces (B-0117).

**Préparée depuis le 30 déc.** (T-0208) : la séance des menaces est finie et la carte libre ; les parties relues par BT4 sont publiées, sous deux noms que cite le wiki de l'entraîneur de Stockfish.

**Le réglage fin sur BT4** (J-2026-12-31-Q) : à essayer avant l'entraînement long si le point du mélange (T-0208) est à zéro ou dessous.

## Satisfait quand

- [ ] l'agent a décidé de la tester ou de l'abandonner, marge contre coût (D-0021)
- [ ] si testée : le mélange mesuré contre le réseau qui joue, et ses suites décidées sur ce verdict
