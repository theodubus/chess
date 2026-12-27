<!-- socle: couche=backlog zone=publique -->
# L-0090 — Lot JA-0009 : trois formes de plus pour la file, le coup d'une itération interrompue et ce que le sixième écran laisse

> statut : fait · origine : J-2026-12-26-J · après : T-0126 · lu : backlog@63294c1e · utilisation-début : 37 % @ 2026-12-26T05:00:00Z, 80 % @ 2026-12-28T02:00:00Z · ref : J-2026-12-27-M · utilisation-fin : inconnue

Des candidats pour la file avant qu'elle ne se vide le 28 déc. (T-0167, J-2026-12-26-C), tous dans `engine/src/search.rs`, chacun en réglage éteint d'un commit révoqué aussitôt :
- **T-0178**, le sixième écran : dix formes rejouées aux profondeurs 12 et 16, ce que la règle en laisse part en match ;
- **T-0126**, le coup d'une itération interrompue, écrit à côté des deux formes de T-0125, dans le même commit de mesure. T-0125 reste à L-0089.

**T-0178 est passée à L-0097** (J-2026-12-27-M) : son code est écrit, elle n'attend plus que des verdicts.

## Revues

### Passe 1 — 2026-12-26

Commits : 47d41f86..5dbb6dec
- Bloquant : `bm` perdait la plupart des réfutations du coup nul, et l'écran la fermait sur ce manque
- Bloquant : la case cochée de T-0126 tenue par un test qui se comparait à la structure qu'il jugeait
- Ouvre : rien
