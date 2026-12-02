<!-- socle: couche=backlog zone=publique -->
# B-0090 — Situer le moteur sur la liste CCRL 40/15 à 4 CPU

> statut : ouvert · origine : J-2026-12-01-G · après : B-0057 · lu : backlog@dd23e5ce · réserve : objectif lointain de Théo (1er déc. 2026), après la version 1 CPU (D-0048) ; demande une machine à plus de deux cœurs physiques et la mesure de Lazy SMP au-delà de deux fils (B-0057) · trié : L-0014

La liste 40/15 de la CCRL note à part les versions qui jouent sur quatre
fils (4 CPU) ; leur note ne vaut que pour cette version, et le haut de la
liste mélangée leur appartient. Le moteur n'est situé que sur la liste à
1 CPU (F-0011), ce que les runners permettent : deux cœurs physiques, deux
parties à la fois, un fil par moteur. Une partie à 4 CPU demande quatre
fils par moteur ; sans ponder, comme à la CCRL, un seul moteur réfléchit
à la fois, d'où quatre cœurs physiques par partie, plus l'arbitre : ni
les runners ni `.github/workflows/classes.yml` ne le font. La machine de
Théo porte huit cœurs physiques (J-2026-11-18-AE) : une partie à la fois,
deux peut-être. Théo en fait l'objectif d'un jour, après la version
1 CPU (J-2026-12-01-G, D-0048).

## Satisfait quand

- [ ] une série à 4 CPU contre des moteurs notés à 4 CPU est relevée, et F-0011 la porte à côté de la note à 1 CPU
