<!-- socle: couche=backlog zone=publique -->
# L-0033 — Lot D-0070 : le θ de la deuxième campagne SPSA dans les défauts du moteur

> statut : fait · origine : J-2026-12-12-V · après : T-0059 · lu : backlog@73048521 · utilisation-début : 10 % @ 2026-12-13T01:50:00Z, 87 % @ 2026-12-14T14:00:00Z · ref : J-2026-12-12-X · utilisation-fin : 37 % @ 2026-12-13T01:50:00Z, 90 % @ 2026-12-14T14:00:00Z

T-0059 seule : le `θ` de la deuxième campagne SPSA écrit dans les
défauts des `reglage!` d'`engine/src/search.rs`, par la rustine éprouvée
`tools/attic/theta2-deuxieme-campagne.patch`, sous D-0070 validée
(J-2026-12-12-U). Elle touche `engine/src/search.rs` et ses tests,
`engine/tests/bench_reference.rs`, `tools/src/bin/spsa.rs`,
`tools/spsa/n19.txt`, la référence du banc dans `README.md` et
`AGENTS.md`, l'attic, F-0010. Hors de L-0032, que la passation menait
avec elle : formée à la reprise, une tâche ouverte après un lot en cours
n'y entrant pas (skill `socle-batch`). Le balayage de mutation suit la
fusion, après la série de T-0058, qui tient encore des runners.

## Revues

### Passe 1 — 2026-12-12

Commits : dfcb45b..eb29a05

Revue adversariale par un sous-agent sur Claude Opus 5.5 (le lot change
plus de 150 lignes de code et de tests), J-2026-12-12-W.
- Bloquant : les commentaires de la marge SEE restés à 94, dont un devenu faux à 90
- Ouvre : B-0105, T-0060
