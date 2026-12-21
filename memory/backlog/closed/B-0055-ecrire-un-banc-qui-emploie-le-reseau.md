<!-- socle: couche=backlog zone=publique -->
# B-0055 — Écrire un banc qui emploie le réseau

> statut : abandonné · origine : J-2026-11-17-AF · priorité : basse · lu : backlog@c40befb4 · ref : J-2026-12-21-AL

**Abandonnée au tri de B-0065** (T-0094, J-2026-12-21-AL) : ce qu'elle devait
mesurer l'est sans elle — la vitesse de l'inférence par le rejeu (skill
`mesurer-l-inference`), l'arbre du réseau qui joue par les écrans au rejeu
(skill `passer-a-l-ecran`) et par l'empreinte de `tools/binaires.sh`, six
positions au réseau embarqué ; rien en usage ne l'a demandée depuis le
29 sept. Un banc au réseau déplacerait aussi sa référence à chaque réseau
embarqué.

Le banc et `tools/timing.sh` évaluent à la main, le moteur joue avec le
réseau (`AGENTS.md`, « c'est plus rapide ») : proposé le 29 sept. 2026,
c'est le préalable à toute mesure de vitesse de l'inférence et à tout
écran en nœuds sur l'arbre qu'on joue. Il déplace la référence du banc,
ses tests et le crible de `engine/src/eval.rs` : il se conçoit, il ne se
bricole pas.

## Satisfait quand

- [x] l'agent a décidé de la tester ou de l'abandonner, marge contre coût (D-0021) : abandonnée (J-2026-12-21-AL)
- [ ] si décidé : un banc mesure la vitesse de l'évaluation qui joue, et `AGENTS.md` le dit
