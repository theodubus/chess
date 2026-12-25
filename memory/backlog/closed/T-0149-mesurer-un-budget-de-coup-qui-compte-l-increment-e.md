<!-- socle: couche=backlog zone=publique -->
# T-0149 — Mesurer un budget de coup qui compte l'incrément entier au lieu de la moitié, simulé à +0,20 point d'accord aux deux cadences

> statut : fait · origine : J-2026-12-24-AG · besoin : B-0131 · lu : backlog@b256814d · ref : J-2026-12-25-A

`time_budget_ms` compte `restant / 12 + incrément / 2`. Rejouée sur les traces de `8+0,08` et de 3+2
(`tools/sonde-alloc/pendule.py`, dans `tools/attic/t0140-sonde-allocation-3-2.patch`), la pendule qui compte
l'incrément entier rend +0,20 point d'accord avec l'oracle aux deux cadences (J-2026-12-24-AG), ~5 Elo si
l'Elo suit l'accord. L'arbre au banc ne change pas ; ce qui change est le temps.

1. **La valeur, choisie sans se flatter** : une grille du diviseur, de la part d'incrément et du facteur des
   douces, choisie sur une moitié des parties des deux traces et lue sur l'autre, plusieurs coupes. La
   valeur retenue est celle du milieu du plateau, pas du sommet.
2. **Le risque à regarder d'abord** : la pendule tend vers moins d'incréments restants, donc la marge avant
   la perte au temps se réduit. Zéro perte au temps à `1+0,01` et à `8+0,08`, sur un match court, avant le vrai.
3. **Le match** à `8+0,08`, douze jobs, en deux temps (ADR-0054). S'il gagne, un contrôle à une cadence longue.

**La grille, écrite le 24 déc. avant de tourner** (`grille.py`) : diviseur 10 à 18, part d'incrément ½ à 2, douces
× 0,7 à × 1,15, cent vingt politiques ; 200 coupes en deux moitiés, dans les deux sens. *Attendu, confiance
faible* : +0,02 à +0,08 doublement hors de l'échantillon. **Un match s'achète** si la moyenne hors échantillon est
au-dessus de zéro sur chacune des deux traces et vaut au moins +0,02 doublement (~2 Elo) ; sinon la tâche se ferme.

## Fait quand

- [x] la valeur retenue et son attendu, lus sur des parties qui ne l'ont pas choisie, au journal (J-2026-12-24-AH)
- [x] le verdict à `8+0,08`, l'attendu et le critère écrits avant, zéro perte au temps ; ou sa fermeture par la grille (J-2026-12-25-A ; le contrôle et l'entrée : T-0158)
