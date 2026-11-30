<!-- socle: couche=backlog zone=publique -->
# T-0015 — Relever le match de N10r10h512 contre N9w50s800 et, s'il gagne, l'embarquer avec ses suites

> statut : fait · origine : J-2026-11-29-D · besoin : B-0013 · après : T-0014 · lu : backlog@1a2398b5 · ref : J-2026-11-30-F

Le relevé des quatre jobs de T-0014 par le skill `rendre-un-verdict`,
puis, si la borne basse est au-dessus de zéro, l'embarquement et ses
suites selon le skill `embarquer-un-reseau` : la révocation révoquée,
`tools/verify.sh` en entier, la pull request fusionnée à CI verte ; F-0007
et F-0008 ; les « Remerciements » du `README.md` selon ADR-0030 ; le
balayage de mutation d'après la fusion, sa prédiction écrite avant.
Sinon, N9w50s800 reste, et le verdict dit pourquoi. Dans les deux cas,
B-0077 suit : clos à l'embarquement, le n° 20 et (e) ne servant plus ;
sinon, Théo télécharge le n° 20 et (e) avant le 18 janv. 2027
(J-2026-11-29-G).

## Fait quand

- [x] les quatre jobs sont relevés et le verdict est au journal, avec son intervalle et son homogénéité (J-2026-11-30-C : +48,90 ± 3,32, p = 0,352)
- [x] si le gain est démontré : le réseau est sur `main`, sa confrontation à l'entraîneur dans le test, F-0007 et F-0008 écrits, le `README.md` à jour (`5bae979`, J-2026-11-30-C, D-0039)
- [x] si le gain est démontré : le balayage de mutation d'après la fusion est relevé contre sa prédiction (run 46374989592 : 161, chaque fichier à son plafond, J-2026-11-30-F)
