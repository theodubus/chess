<!-- socle: couche=backlog zone=publique -->
# T-0210 — Rendre les trois verdicts de n10r16h384mg400 : son contrôle à 60+0,6, contre le réseau qui joue, contre n10r16h768g400 ; l'embarquer s'il bat le réseau qui joue

> statut : fait · origine : J-2026-12-30-K · besoin : B-0117 · lu : backlog@a4902d2f · ref : J-2026-12-31-J

Les trois matchs, leurs attendus, leurs critères et leur rang sont écrits en J-2026-12-30-K. Le deuxième peut faire entrer le réseau ; le troisième ne sert qu'à la forme de l'entraînement long (B-0028).

**Le deuxième est rendu** : +4,59 ± 2,76 contre le réseau qui joue, il s'embarque (J-2026-12-30-AA). Les six tests qui supposaient 512 unités sont adaptés avec l'accord de Théo (D-0137). Un septième, dans `tools/nnue-train`, passait par sa graine ; il est corrigé avec son accord aussi (D-0140, J-2026-12-31-F), et **le réseau est embarqué** (J-2026-12-31-H).

## Fait quand

- [x] le contrôle à `60+0,6` contre n10r16h512g400, au journal contre son attendu (J-2026-12-30-U : +22,27 ± 5,48)
- [x] le match contre le réseau qui joue, de même ; s'il gagne, son contrôle à `60+0,6` puis son embarquement (skill `embarquer-un-reseau`), ou la raison écrite de ne pas l'embarquer (J-2026-12-30-AA : +4,59 ± 2,76, sous le +5 qui demandait un contrôle ; embarqué, J-2026-12-31-H)
- [x] le match direct contre n10r16h768g400, de même, et la forme de l'entraînement long écrite dans B-0028 (J-2026-12-31-J : +3,33 ± 2,76)
