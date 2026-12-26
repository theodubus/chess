<!-- socle: couche=backlog zone=publique -->
# T-0174 — Mesurer la pendule à contrôle annoncé avec incrément : l'incrément entier et la dure à quatre budgets

> statut : fait · origine : D-0119 · besoin : B-0131 · lu : backlog@90415625 · ref : J-2026-12-26-AC

La troisième suggestion de la cinquième revue de cap (D-0119, J-2026-12-25-AV). Quand l'interface annonce un contrôle, quarante coups en N, plus un
incrément par coup, la pendule garde la règle de septembre : un demi-incrément au budget, la dure à trois budgets. T-0149 l'a remplacée partout ailleurs,
+5,23 ± 2,50 Elo. C'est la cadence des tournois longs, 40 coups en 90 minutes et trente secondes par coup.

**La forme** : `CONTROL_INCREMENT_PERCENT=100`, `CONTROL_HARD_PERCENT=400`, deux `reglage!` dont les défauts rendent la pendule en place à la
milliseconde. Sans incrément, `40/15` compris, rien ne change. La rustine : `tools/attic/t0174-pendule-a-controle.patch`.

**Le test qui affirme le contraire** : `le_budget_dhorloge_est_exact`, une minute, trente coups annoncés, 100 ms d'incrément, attend 2 050 ms ; la
forme en rend 2 100. C'est le seul de la suite du moteur à tomber. La demande est posée, D-0122 ; le contrôle, huit jobs à `40/60+0,3`, est dans la file (J-2026-12-26-B).

## Fait quand

- [x] les deux réglages, leurs défauts à la milliseconde de la pendule en place, leur test, commités puis révoqués (`fcd5da67`), la rustine à l'attic
- [x] le verdict à `40/8+0,04`, l'attendu et le critère écrits avant, zéro perte au temps, au journal (J-2026-12-26-B, +3,27 ± 2,52)
- [x] adoptée : la demande validée (D-0122), les défauts changés, et un contrôle à une cadence plus longue (J-2026-12-26-AC)
