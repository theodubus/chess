<!-- socle: couche=decisions zone=publique -->
# ADR-0060 — Une technique qui perd chez nous et gagne ailleurs ne se ferme pas avant d'avoir lu comment elle y gagne

> statut : acceptée · date : 2026-12-30 · ref : C-0017@ce90b6f7, J-2026-12-28-B@a36334e9, J-2026-12-30-Q@a1d94e90 · lu : decisions@6c06cb46

## Contexte

Les seize seaux de sortie ont perdu 9,68 ± 2,70 Elo (J-2026-12-28-B@a36334e9), et j'ai fermé l'idée sur ce match. Théo demande, le 30 déc., si l'on ne devrait pas chercher d'abord comment les autres moteurs la rendent rentable. La lecture a pris dix minutes : Caissa gagne avec seize seaux, mais choisis autrement que les nôtres (J-2026-12-30-Q). Notre match ne jugeait que notre découpe.

## Décision

Quand une technique perd ici alors qu'un moteur plus fort la joue, sa fermeture attend une lecture : le commit qui l'y a fait entrer, son test publié, ce qui la distingue de la nôtre et ce qui l'accompagne. La différence devient un candidat, avec son attendu, ou la raison de ne pas l'essayer s'écrit au journal.

- **La lecture est courte**, une demi-heure au plus, et vient après le verdict : elle ne retarde aucun match.
- **Elle vaut surtout pour ce qui coûte la carte de Théo** : là, elle se fait avant l'entraînement, avec l'attendu.
- **Elle ne rejoue pas la même chose** : sans différence trouvée, le verdict tient.
- **Un gain publié n'est pas une preuve ici** ; il dit où chercher, le match tranche.

## Conséquences

Le skill `rendre-un-verdict` la porte. Pour la défaire : l'en retirer, si dix lectures de suite n'ont donné aucun candidat gagnant.
