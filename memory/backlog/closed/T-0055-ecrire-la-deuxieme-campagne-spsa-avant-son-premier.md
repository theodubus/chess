<!-- socle: couche=backlog zone=publique -->
# T-0055 — Écrire la deuxième campagne SPSA avant son premier job, puis la lancer

> statut : fait · origine : J-2026-12-12-A · besoin : B-0104 · lu : backlog@526a1a03 · ref : J-2026-12-12-E

Une entrée de journal, sur le modèle de J-2026-12-02-I, écrite avant le
premier job : le moteur réglé (`main`, N10r16h512, 2,85), l'état de
départ (`tools/spsa/n19.txt` relu contre les défauts de
`engine/src/search.rs`), la plage de `SINGULAR_MARGIN` réexaminée et
tranchée, le budget, le bruit attendu, la règle de fin et l'attendu ;
puis la chaîne de `spsa.yml` lancée sur dix jobs, ses runs au journal.
La série de B-0096 prend six jobs à côté : seize au plus (D-0004).
Pas un mardi entre 1 h et 5 h 30, heure de Paris (le balayage).

## Fait quand

- [x] la forme, le budget, la règle de fin et l'attendu de la campagne sont au journal avant son premier job
- [x] la chaîne est lancée, ses runs et sa fin attendue au journal
