<!-- socle: couche=backlog zone=publique -->
# B-0134 — Tenir un registre gain-coût par chantier de force : l'espéré à l'entrée, le réalisé à la clôture, le critère d'arrêt

> statut : ouvert · origine : J-2026-12-15-Z · lu : backlog@e8df8465

Un chantier de force entre au backlog sur une marge estimée contre un
coût (ADR-0032), mais rien ne garde ces deux nombres ni ne les confronte
au réalisé. B-0021 en est l'exemple du jour : entré pour entraîner un
réseau à couches, il demande désormais le produit creux, peut-être la
vectorisation des couches flottantes, avant même son match
(J-2026-12-15-W). Un chantier dont le coût double sans que son gain
espéré change doit se voir, et se rejuger contre les autres.

## Satisfait quand

- [ ] chaque besoin de force ouvert porte son gain espéré (un intervalle d'Elo), son coût prévu (runners, carte de Théo, points de session) et son critère d'arrêt
- [ ] à sa clôture, le réalisé s'y inscrit, et un chantier dont le coût dépasse le double du prévu se signale à la revue de cap, à défaut à l'état
- [ ] l'Elo gagné par semaine et par lot se lit sur ce registre
