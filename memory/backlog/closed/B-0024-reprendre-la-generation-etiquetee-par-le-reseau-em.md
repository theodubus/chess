<!-- socle: couche=backlog zone=publique -->
# B-0024 — Reprendre la génération, étiquetée par le réseau embarqué

> statut : fait · origine : D-0004 · après : B-0023 · lu : backlog@575bbb05 · ref : D-0080, J-2026-12-19-A

La génération est en pause depuis le 31 oct. 2026 : le stock dépasse ce
que la carte consomme. Elle reste en pause tant que c'est vrai, et les
runners ne portent jamais plus de seize travaux à la fois : hypothèse de l'agent validée par Théo le 12 nov. 2026 (D-0004), notée « supposée ».
Elle reprend par une tranche de taille écrite d'avance, au budget que le
test à 1 250 nœuds aura désigné, quand un entraînement prévu demande plus
de positions que le stock n'en porte. Ce budget est 1 250 nœuds (J-2026-12-14-N) ; le défaut de
`nnue-datagen.yml` est resté à 5 000, la tranche passe `noeuds`. Elle s'étiquette par le réseau qui
joue parce que le tour de boucle paie : à volume, budget et recette
égaux, les données d'un étiqueteur ~+40 plus fort ont rendu +10,15 ±
3,33 au réseau (J-2026-11-18-DD) ; les données d'un vieil étiqueteur se
remplacent avant de s'empiler.

Avant la tranche, l'adjudication du générateur se resonde à l'échelle de
l'étiqueteur du jour : elle n'a été mesurée qu'au réseau N0 (F-0009), par
la rustine `tools/attic/n7-sonde-adjudication.patch` (relecture de
B-0049).

**Relevée par D-0080** (Théo, 15 déc.) : de priorité basse à normale,
et lancée tout de suite, sans attendre qu'un entraînement prévu manque
de positions. La raison : ses deux leviers sont mesurés et vont dans le
même sens — un étiqueteur plus fort (+10,15 ± 3,33) et 1 250 nœuds
contre 2 500 (+5,46 ± 3,23, J-2026-12-14-N). Elle tourne sur les
runners pendant la séance C5 sur la carte de Théo, et partage avec les
matchs le plafond de seize travaux à la fois (D-0004) : elle passe
pendant que JA-0009 en est au code et aux écrans.

## Satisfait quand

- [x] l'adjudication du générateur est resondée à l'échelle de l'étiqueteur (T-0072, J-2026-12-15-R)
- [x] la taille de la tranche et sa raison sont écrites avant de lancer (T-0073, J-2026-12-15-S)
- [x] la tranche est close, chaque vague dans ses attendus (T-0074, J-2026-12-19-A : 192 jobs, 16,82 G positions apprises, les taux dans leurs fourchettes à chaque vague, les écarts de débit diagnostiqués)
