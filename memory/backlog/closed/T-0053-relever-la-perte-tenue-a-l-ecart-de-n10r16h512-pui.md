<!-- socle: couche=backlog zone=publique -->
# T-0053 — Relever la perte tenue à l'écart de N10r16h512, puis lancer son match contre N10r10h512, l'attendu, le critère et la puissance écrits avant

> statut : fait · origine : J-2026-12-11-C · après : T-0052 · besoin : B-0020 · lu : backlog@3e0276a5 · ref : J-2026-12-11-L

La perte tenue à l'écart de N10r16h512 (`nnue-validation.yml`, `ROI`
16), contre son attendu de J-2026-12-04-AB (−0,00003 à −0,00015 sous
N10r10h512 sur les trois jobs tenus) : un diagnostic, qui ne décide pas
le match. Puis le match (skill `lancer-un-match`) contre N10r10h512 à
`8+0,08`, binaire AVX2 des deux côtés, l'attendu et la puissance de
J-2026-12-04-AC relus : B-0020 dit quatre jobs, J-2026-12-04-AC en
propose huit (± 2,3 Elo contre ± 3,3) ; la longueur se fixe au
lancement, avec sa raison, et seize jobs au plus sur le compte
(D-0004).

## Fait quand

- [x] la perte tenue à l'écart, son attendu et son relevé, sont au journal avant le premier job du match
- [x] l'attendu, le critère, la puissance et la longueur du match sont au journal avant son premier job
- [x] les jobs sont lancés, leurs runs, leurs graines et la fin attendue au journal
