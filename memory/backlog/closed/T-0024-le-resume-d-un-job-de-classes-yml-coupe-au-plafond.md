<!-- socle: couche=backlog zone=publique -->
# T-0024 — Le résumé d'un job de classes.yml coupé au plafond rend le vecteur pentanomial de ses paires finies, par tools/paires.sh

> statut : fait · origine : J-2026-12-02-A · besoin : B-0091 · lu : backlog@e2fc779f · ref : ce commit

Un commit : l'étape « Résumé » de `.github/workflows/classes.yml`, qui
tourne déjà après un job coupé (`if: always()`), passe `/tmp/match.log`
à `tools/paires.sh` quand le journal n'a pas de ligne `Ptnml` finale, et
écrit au résumé le vecteur des paires finies au format de fastchess,
avec le nombre de parties écartées sans leur jumelle, que le script
signale. Le relevé de l'étalonnage Mr Bob contre Demolito l'a encore fait
à la main pour un job coupé à 5 h 50 (46713695437, six paires finies,
`tools/paires.sh` d'accord avec la relecture partie par partie), et un
autre a fini à 5 h 48 (J-2026-12-02-A).

## Fait quand

- [x] un job de `classes.yml` coupé avant la fin de son match rend, dans son résumé, le vecteur pentanomial de ses paires finies et le nombre de parties écartées, constaté sur un run réel — runs 46848025535 et 46848643678, coupés exprès en plein match (J-2026-12-02-E)
- [x] ce vecteur est celui que `tools/paires.sh` rend sur le journal complet du job (`classes-log`) — sur le journal du job, qui en porte les lignes par `tee`, l'artefact étant servi par un hôte que le proxy refuse (J-2026-12-02-E)
