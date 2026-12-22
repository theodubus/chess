<!-- socle: couche=backlog zone=publique -->
# B-0139 — Réentraîner le réseau qui joue à la recette en étapes, et le mesurer contre lui

> statut : fait · origine : J-2026-12-18-C · lu : backlog@8057cd0a · ref : B-0123, F-0007, F-0009, J-2026-12-21-AE

La recette en étapes a battu la décroissance en cosinus, +4,59 ± 3,33
Elo à `8+0,08`, mais à 400 superlots et sur les 7,18 G positions de
e125t (J-2026-12-18-C) ; elle devient celle des réseaux suivants. Le
réseau qui joue, N10r16h512, a appris 800 superlots sur 16,81 G, au
cosinus (F-0007). Un réseau suivant, entraîné aux étapes et mesuré
contre lui, mêlerait la recette à son propre levier (skill
`preparer-une-seance`, un levier par réseau).

**Le test** : N10r16h512 refait aux étapes — ses données (C4,
`tools/c3-donnees.tsv`), son architecture, ses 800 superlots, au lot de
16 384, `--etape` aux proportions de l'exemple, 36, 36, 582 et 146 —,
mesuré directement contre le réseau qui joue, un réglage de recette ;
s'il gagne, il s'embarque (skill `embarquer-un-reseau`) et sert de base
aux leviers suivants.

**Attendu** : 0 à +8 Elo, confiance faible — le +4,59 mesuré à 400
superlots, rien ne disant comment l'écart bouge avec les passes.
**Coût** : une séance de la carte de Théo, ~17 h à 77,8 s par superlot
(e125te, J-2026-12-17-O), qui peut partager celle du réseau de la
tranche de B-0024 ; un match de quatre jobs, ~13 000 parties au budget
de F-0014. **Ordre** : la prochaine séance qui a de la place, à côté de
son réseau principal — L-0049 en fait une séance à elle seule, la
carte étant libre jusqu'aux données de B-0024 (J-2026-12-18-AA).

## Satisfait quand

- [x] le réseau entraîné aux étapes sur les données et les superlots du réseau qui joue, dans ses attendus de séance
- [x] son match contre le réseau qui joue, à `8+0,08`, et le verdict au journal, embarqué ou non
