<!-- socle: couche=backlog zone=publique -->
# B-0087 — Fusionner la pull request 333, L-0007 et L-0008

> statut : fait · origine : J-2026-11-30-I · pour : humain · lu : backlog@b6ba76e3 · ref : J-2026-11-30-J

La pull request 333 porte la clôture de L-0007 (le balayage d'après la
fusion de N10r10h512 à son plafond) et L-0008 (B-0068 : le refus des
vecteurs égaux de `tools/mettre-en-commun.sh` cède où le hasard
l'explique), puis la passation. Sa CI était verte sur `71ff209`, sa revue
faite ; le hook refuse à l'agent la fusion par `gh api`, et la session
n'avait pas l'outil GitHub que la politique lui ouvre (J-2026-11-30-I).

Le geste de Théo : sur la page de la pull request 333, « Merge pull
request », méthode « merge » (comme la 332), une fois la CI verte sur sa
dernière tête ; ou, depuis sa machine, `gh pr merge 333 --merge`. La
session suivante (« reprends ») trouve alors la passation sur `main`.

## Satisfait quand

- [x] la pull request 333 est fusionnée dans `main` (`db60b1d`, J-2026-11-30-J)
