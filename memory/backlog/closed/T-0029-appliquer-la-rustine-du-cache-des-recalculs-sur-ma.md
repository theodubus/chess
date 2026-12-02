<!-- socle: couche=backlog zone=publique -->
# T-0029 — Appliquer la rustine du cache des recalculs sur main et mesurer son temps au rejeu, la puissance écrite avant

> statut : fait · origine : J-2026-12-02-H · besoin : B-0018 · lu : backlog@1ea9543b · ref : J-2026-12-02-R

Pendant que la campagne SPSA tourne (D-0052) : la rustine
`tools/attic/f2-cache-des-recalculs.patch` portée sur le `main` qui
embarque N10r10h512, construite, confrontée en test à l'arbre sans elle
(nœuds identiques), puis mesurée au rejeu par le skill
`mesurer-l-inference`, cent vingt tours (F-0021), la puissance écrite
avant. Une optimisation pure : pas de match.

## Fait quand

- [x] la rustine s'applique et se construit sur `main`, et le banc rend le même nombre de nœuds avec et sans elle
- [x] son temps au rejeu est au journal, sur cent vingt tours, à côté de la puissance écrite avant
- [x] le verdict est écrit : fusionnée si le gain est démontré, sinon l'attic dit pourquoi elle y reste
