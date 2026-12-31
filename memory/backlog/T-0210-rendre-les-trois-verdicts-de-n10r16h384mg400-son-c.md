<!-- socle: couche=backlog zone=publique -->
# T-0210 — Rendre les trois verdicts de n10r16h384mg400 : son contrôle à 60+0,6, contre le réseau qui joue, contre n10r16h768g400 ; l'embarquer s'il bat le réseau qui joue

> statut : ouvert · origine : J-2026-12-30-K · besoin : B-0117 · lu : backlog@a4902d2f

Les trois matchs, leurs attendus, leurs critères et leur rang sont écrits en J-2026-12-30-K. Le deuxième peut faire entrer le réseau ; le troisième ne sert qu'à la forme de l'entraînement long (B-0028).

**Le deuxième est rendu** : +4,59 ± 2,76 contre le réseau qui joue, il s'embarque (J-2026-12-30-AA). Les six tests qui supposaient 512 unités sont adaptés avec l'accord de Théo (D-0137). **Un septième est tombé dans `tools/nnue-train`** : il passait par sa graine, sa forme corrigée est prête, `tools/attic/t0210-confrontation-huit-bits.patch`, et demande son accord (D-0140, J-2026-12-31-F). À la réponse : les deux rustines, puis les faits, tels que `a221c89d` les écrivait.

## Fait quand

- [x] le contrôle à `60+0,6` contre n10r16h512g400, au journal contre son attendu (J-2026-12-30-U : +22,27 ± 5,48)
- [ ] le match contre le réseau qui joue, de même ; s'il gagne, son contrôle à `60+0,6` puis son embarquement (skill `embarquer-un-reseau`), ou la raison écrite de ne pas l'embarquer (J-2026-12-30-AA : +4,59 ± 2,76, sous le +5 qui demandait un contrôle ; l'embarquement attend D-0140)
- [ ] le match direct contre n10r16h768g400, de même, et la forme de l'entraînement long écrite dans B-0028
