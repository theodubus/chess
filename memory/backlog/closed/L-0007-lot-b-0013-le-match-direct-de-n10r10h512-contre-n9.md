<!-- socle: couche=backlog zone=publique -->
# L-0007 — Lot — B-0013 : le match direct de N10r10h512 contre N9w50s800 relevé et, s'il gagne, l'embarquement

> statut : fait · origine : J-2026-11-30-B · après : L-0006, T-0015 · lu : backlog@dd8816a5 · utilisation-début : 6 %, 1 % · ref : J-2026-11-30-F · utilisation-fin : 42 %, 6 %

La seconde moitié de B-0013 (JA-0002) : les quatre jobs du match direct
de N10r10h512 contre N9w50s800 (J-2026-11-29-H) relevés par le skill
`rendre-un-verdict`, contre le critère écrit avant ; s'il gagne,
l'embarquement par le skill `embarquer-un-reseau` — la révocation
révoquée, `tools/verify.sh` en entier, F-0007 et F-0008, le `README.md`,
la pull request fusionnée à CI verte, puis le balayage de mutation
d'après la fusion, sa prédiction écrite avant (J-2026-11-30-A : 161) ;
sinon, N9w50s800 reste et le verdict dit pourquoi. B-0077 suit dans les
deux cas. Il touche `engine/src/nnue.rs` (par le commit du candidat,
déjà écrit), la mémoire et le `README.md`.

## Revues

### Passe 1 — 2026-11-30

Commits : e2fbdbb..60985f9

Relue par l'agent lui-même, sur le dossier court (125 lignes de code et de tests, aucun garde-fou).

- Ouvre : rien
