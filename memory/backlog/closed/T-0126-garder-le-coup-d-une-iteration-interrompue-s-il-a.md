<!-- socle: couche=backlog zone=publique -->
# T-0126 — Garder le coup d'une itération interrompue s'il a été entièrement cherché, l'échéance douce recalée, et le mesurer

> statut : fait · origine : J-2026-12-23-Y · besoin : B-0122 · lu : backlog@eeb1c8a0 · ref : J-2026-12-26-AW

Le mécanisme de B-0122, sur la pendule que laisse T-0125 : un coup neuf d'une
itération interrompue n'est rendu que s'il a été entièrement cherché, et
l'échéance douce se recale. Il touche un invariant d'`AGENTS.md`, qu'une ADR
récrit s'il gagne (C-0017@ce90b6f7).

**Le temps jeté n'est plus que de 4,3 %** (J-2026-12-23-AJ) : tout récupérer vaudrait au
plus ~7 Elo. Son attendu se récrit avant son code.

**Elle n'attend plus T-0125** (J-2026-12-26-J) : la simulation n'attend rien des facteurs de T-0125, et 0,9 % des coups seulement
sont interrompus sur la pendule en place. Écrite, `KEEP_PARTIAL` ; l'échéance douce ne se recale pas, rien n'étant à lui rendre.

## Fait quand

- [x] un test garde qu'un coup partiellement cherché n'est jamais rendu
- [x] son verdict à `8+0,08`, l'attendu et le critère écrits avant, au journal (J-2026-12-26-AW)
