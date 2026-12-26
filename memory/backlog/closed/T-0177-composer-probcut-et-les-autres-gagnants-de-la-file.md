<!-- socle: couche=backlog zone=publique -->
# T-0177 — Composer ProbCut et les autres gagnants de la file sur le main du jour, et mesurer le groupe avant qu'il n'entre

> statut : fait · origine : J-2026-12-25-BN · besoin : B-0160 · après : T-0168, T-0144, T-0145, T-0146 · lu : backlog@27faa6e0 · ref : J-2026-12-26-AI

ProbCut a gagné +4,84 ± 2,55 Elo à `8+0,08` (J-2026-12-25-BN). La règle de T-0167 le fait attendre les autres gagnants, qui partagent sa base au nœud près :
tous se composent sur le `main` du jour, et le groupe se mesure contre lui (skill `passer-a-l-ecran`, point 5). `main` a changé de temps depuis, par T-0173,
jamais d'arbre à `8+0,08`.

**Quand** : les verdicts des tâches qui précèdent rendus, ou plus tôt si la file se vide. Les gagnants d'après, T-0148, T-0152 et T-0171, font le
groupe suivant s'ils ne sont pas lus.

**Si T-0175 est entrée d'ici là**, la rustine de ProbCut ne compile plus telle quelle : `stage_moves` a laissé la place à `tactical_moves(board, node.tt_move, …)`, et
`NO_CONTEXT` ne sert plus qu'aux tests (revue de L-0087).

**Composé à deux le 26 déc.** (J-2026-12-26-T), sans attendre les autres : ProbCut et T-0175, dont l'ardoise change un test que D-0121@99f48991 valide. `capp`, `plein`, T-0135
et T-0124, s'ils gagnent, font le groupe suivant.

**À son entrée**, le cumul depuis le dernier contrôle à cadence longue passe +10 : +5,23 de la pendule, puis ce groupe. Le premier contrôle de groupe
d'ADR-0055 se lance donc avec elle (B-0159).

## Fait quand

- [x] l'arbre du groupe contre le produit de ses membres, puis privé de chacun, au journal (J-2026-12-26-T)
- [x] son attendu et son critère écrits avant son match, et son verdict à `8+0,08` (J-2026-12-26-T, J-2026-12-26-AI)
- [x] adopté : le groupe dans `main`, et le contrôle à `60+0,6` dans la file, qui le lance seule (J-2026-12-26-AI)
