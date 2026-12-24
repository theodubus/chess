<!-- socle: couche=backlog zone=publique -->
# T-0139 — Passer au quatrième écran commun ce que les trois premiers n'ont pas vu : nulles, table, racine, quiescence, historiques

> statut : fait · origine : J-2026-12-23-BN · besoin : B-0115 · lu : backlog@08976545 · ref : J-2026-12-24-U

Les trois premiers écrans (T-0105, T-0121, T-0134) laissent sans mesure une vingtaine de formes connues,
petites et peu chères : la répétition à venir et la nulle à ±1 (B-0114) ; la petite ProbCut par la table,
la coupure par les enfants, les singulières plus tôt, l'aspiration, l'ordre de la racine, la quiescence
bornée, deux corrections de l'évaluation (B-0115) ; le second usage du score singulier (B-0126) ;
l'historique des premiers plis et la continuation après une capture (B-0110) ; et l'élagage par
l'historique, fermé avant que celui-ci porte un malus.

Un seul binaire à interrupteurs, `ECRAN3`, sur le moteur de `main` ; le rejeu à la profondeur 16, où le
moteur joue (B-0153). Protocole, attendus et règle : J-2026-12-23-BN. Chaque forme désignée reçoit
sa tâche ; aucune ne part en match avant celles de la file.

**L'écran est lu** (J-2026-12-24-E). Fermées : `hist`, `singb`, `rac`, `aspv`. En queue : `sing:6`, `fpsoft`.
Candidates : `petit:428`, `etc:4`, `fpc`, `cc4`, `qsoft`, `aspn`, `cyc`, `qs:2`, `basly`, `nul2`, `cmaj`,
`nul1`, `ccap`, `r96`, `fin`. **Leurs tests relus** (J-2026-12-24-M) : cinq partent, `aspn` (T-0142),
`qs:2` (T-0143), `cyc` (T-0144), `fpc` (T-0145) et `ccap` (T-0146) ; `cmaj` se ferme ; les neuf autres
attendent leurs verdicts dans T-0148. Les cinq candidats sont à l'attic, relus (J-2026-12-24-Q).

## Fait quand

- [x] l'arbre de chaque forme à la profondeur 16, au journal, contre un attendu écrit avant (J-2026-12-24-E)
- [x] chaque forme fermée avec sa raison, chaque forme désignée avec sa tâche et son candidat à l'attic (J-2026-12-24-E, J-2026-12-24-M, J-2026-12-24-Q ; les neuf autres : T-0148)
