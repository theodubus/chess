<!-- socle: couche=backlog zone=publique -->
# T-0125 — Écrire et mesurer dans la pendule la stabilité du score et l'instabilité du meilleur coup, les deux formes de Reckless

> statut : ouvert · origine : J-2026-12-23-Y · besoin : B-0127 · après : T-0122 · lu : backlog@eeb1c8a0

Les deux formes de B-0127, sur la pendule que laisse T-0122 : le temps selon la
stabilité du score (`246a521` de Reckless, « 6.15 +- 4.12 » à `8.0+0.08s`) et
selon les changements de meilleur coup à la racine (`781078d`, « 4.00 +- 2.68 »
à `40.0+0.40s`).

**À la sonde du 23 déc.** (J-2026-12-23-AJ), la stabilité du score porte un signal net, les
changements de coup dans l'itération presque aucun : la première forme d'abord, simulée
sur `tools/references/sonde-allocation-2026-12-23.jsonl.xz` avant tout match.

**La simulation ne montre aucun gain** (J-2026-12-23-AN) : −0,05 pli (−0,12 à +0,04) pour la
stabilité du score, 0,00 (−0,03 à +0,02) pour les changements de coup. Elle passe derrière les
candidats de L-0069 ; elle ne se ferme pas, faute d'une mesure en jeu.

**Sur la pendule réglée** (J-2026-12-29-S) : deux matchs dans la file, la part des nœuds du meilleur coup (`INC_EFFORT_SLOPE` à 266), au 11e rang, et la stabilité du score (`INC_SCORE_SLOPE` à 416), au 34e ; ils remplacent ceux de l'ancienne pendule, dont aucun job n'était parti.

## Fait quand

- [ ] leur verdict à `8+0,08`, l'attendu et le critère écrits avant, au journal
