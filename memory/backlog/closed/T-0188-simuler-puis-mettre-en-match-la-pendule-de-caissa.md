<!-- socle: couche=backlog zone=publique -->
# T-0188 — Simuler puis mettre en match la pendule de Caissa : le temps selon l'écart du score à l'évaluation de la racine, et moins de temps en retard à la pendule

> statut : fait · origine : J-2026-12-26-BA · besoin : B-0127 · lu : backlog@d0f92fed · ref : J-2027-01-01-C

Deux règles de Caissa, l'une neuve, l'autre en réserve à B-0062 (J-2026-12-26-BA) :
- **l'écart du score à l'évaluation statique de la racine**, fois le logarithme de la profondeur, borné, allonge ou raccourcit la douce : `a597425`, +2,96 ± 1,80 à `10+0,1`, +1,47 ± 1,68 à `60+0,6` ;
- **moins de temps en retard à la pendule**, jamais plus en avance : `eee9530`, +5,62 ± 3,34 à `10+0`, +3,97 ± 2,36 à `8+0,08`, +1,30 ± 1,96 à `60+0,6`. Le candidat contre sa référence creuse l'écart
  que l'auto-jeu annule : B-0062 se trompait en l'excluant d'un match contre soi-même.

La première se simule sur les traces de T-0125, si elles portent l'évaluation de la racine ; la seconde demande deux pendules, donc un match.

**Sans attendre T-0125** (J-2026-12-27-K) : chaque forme se mesure seule contre la même base, et les gagnantes se composent après.

**Sur la pendule réglée** (J-2026-12-29-S) : son match se joue par `INC_BEHIND_PERCENT` à 75, au 22e rang de la file, avant tout job de l'ancien.

## Fait quand

- [x] la première simulée sur la trace de T-0125 ou de T-0140, ou la raison écrite que la trace ne la porte pas (J-2026-12-27-K : fermée, −0,064 doublement)
- [x] la seconde simulée à deux horloges, puis en `reglage!` éteint, son attendu et son critère écrits avant (J-2026-12-27-K)
- [x] son verdict au journal : abandonnée, −0,83 ± 3,50 à six jobs (J-2027-01-01-C)
