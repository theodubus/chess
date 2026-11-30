<!-- socle: couche=backlog zone=publique -->
# T-0016 — Faire céder le refus des vecteurs égaux de mettre-en-commun.sh où le hasard l'explique, et refuser toujours le même journal passé deux fois

> statut : fait · origine : J-2026-11-30-G · besoin : B-0068 · lu : backlog@b3d1c116 · ref : J-2026-11-30-H

Un commit : `tools/mettre-en-commun.sh` calcule exactement la probabilité
que deux matchs indépendants de n paires coïncident, sous la loi commune de
tous les matchs, et ne refuse deux vecteurs égaux que si elle passe sous
1 % sur l'ensemble des paires de matchs ; il refuse toujours le même
journal passé deux fois. Son commentaire et `tools/README.md` cessent de
dire qu'une graine répétée recopie un match (modèle de menace : B-0068).

## Fait quand

- [x] dix jobs de dix paires, deux au même vecteur, se mettent en commun (code 0) et la coïncidence se dit — des cas de `tools/mettre-en-commun-test.sh` qui échouent sur le script d'avant (quatre, J-2026-11-30-G, confirmé par la revue)
- [x] deux grands matchs identiques (C21, C21) restent refusés, code 3 — le cas d'avant, inchangé (p = 2,565e-7)
- [x] le même journal passé deux fois est refusé, code 3, même minuscule (un journal d'une paire de cinq)
- [x] la probabilité de coïncidence retombe sur un cas calculé à la main (5/9), et sur l'énumération brute à dix paires (0,01351)
