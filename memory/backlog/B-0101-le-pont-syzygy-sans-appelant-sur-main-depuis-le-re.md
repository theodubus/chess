<!-- socle: couche=backlog zone=publique -->
# B-0101 — Le pont Syzygy sans appelant sur main depuis le refus du sondage : le garder ou le retirer à l'attic

> statut : ouvert · origine : J-2026-12-05-E · lu : backlog@061529b0 · réserve : sans effet sur le jeu ni sur l'arbre ; le classement de B-0097 range le sondage au rang 3, rien ne le rappelle (J-2026-12-22-AG) ; déclencheur : la clôture de JA-0009, où le pont se garde ou part à l'attic · trié : L-0084

Le sondage Syzygy a été refusé par son critère (J-2026-12-05-E) : la
révocation `303a5d3` reste, et le code de T-0040 vit à l'attic. Mais le
pont de T-0039 est resté sur `main` — `engine/src/syzygy.rs` (`pub mod
syzygy` dans `lib.rs`), la dépendance `shakmaty-syzygy` à la version
exacte, ses dix tables à trois pièces (`engine/tests/syzygy/`, 68 Ko),
ses tests et le paragraphe de `README.md` qui le présente. Rien ne
l'appelle hors de ses tests.

Le dépôt retire ce qu'un match refuse, pour ne pas accumuler de code
« au cas où » (`tools/attic/README.md`). Le pont n'était pas le
changement mesuré, mais il n'a plus d'autre usage que de porter
`tools/attic/t0040-sondage-syzygy.patch`, qui s'applique sur lui.

Les deux issues : le garder, avec la raison écrite (la rustine reste
applicable, une réouverture coûte moins) ; ou le retirer à l'attic, en
une rustine sur laquelle `t0040` s'applique ensuite, la colonne
« s'applique sur `main` ? » de chacune mise à jour, et le banc au nœud
près (le pont ne touche pas l'arbre). Rien ne presse : sans appelant, il
ne coûte qu'une compilation et une dépendance. L'issue tranche aussi le
statut d'ADR-0047, encore « acceptée » alors que le sondage qu'elle
décrit est refusé (J-2026-12-05-F).

## Satisfait quand

- [ ] le pont est gardé avec sa raison écrite, ou retiré de `main` à l'attic sans changer le banc, `engine/tests/rustines_attic.rs` d'accord avec le registre
