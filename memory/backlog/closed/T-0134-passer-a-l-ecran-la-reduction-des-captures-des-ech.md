<!-- socle: couche=backlog zone=publique -->
# T-0134 — Passer à l'écran la réduction des captures, des échecs et des coups non réduits, puis mesurer ce qu'il désigne

> statut : fait · origine : J-2026-12-23-AT · besoin : B-0116 · lu : backlog@6fc74d82 · ref : J-2026-12-27-B

Le moteur ne réduit que les tranquilles qui ne donnent pas échec ; Stockfish 19 réduit
tout coup au-delà du premier. Quatre formes derrière un interrupteur, dans une sonde
déposée à l'attic : les captures perdantes, toutes les captures (la note tient à la seule
victime, faute d'historique des captures, B-0056), les échecs tranquilles, et la recherche
pleine raccourcie d'un pli quand la réduction attendue est forte. Protocole, attendus et
règle : J-2026-12-23-AT.

L'invariant d'`AGENTS.md` sur les coups qu'on ne réduit jamais ne se récrit que si une
forme gagne son match, par une ADR.

**`echr` est abandonnée**, +0,31 ± 2,57 (J-2026-12-26-O) ; **`capp` adoptée**, +3,10 ± 2,56, elle entre par le groupe de T-0189 ; **`plein` pas adoptée**, +1,09 ± 1,81.

## Fait quand

- [x] l'arbre de chaque forme et ses dégâts au rejeu, au journal, contre les attendus écrits avant (J-2026-12-23-AU)
- [x] ce que l'écran désigne : le candidat à l'arbre de sa variante, à l'attic, et son verdict à `8+0,08`, l'attendu et le critère écrits avant ; ou la fermeture, par la règle (`echr` J-2026-12-26-O, `capp` J-2026-12-26-AB, `plein` J-2026-12-27-B)
