<!-- socle: couche=backlog zone=publique -->
# L-0093 — Lot JA-0009 : le remplacement en table et son coup mis en match, et le déterminisme jugé aux nœuds

> statut : fait · origine : J-2026-12-26-AW · après : T-0185 · lu : backlog@9c002b86 · utilisation-début : 6 % @ 2026-12-26T21:50:00Z, 51 % @ 2026-12-28T14:00:00Z · ref : J-2026-12-27-M · utilisation-fin : inconnue

Deux travaux de conteneur pendant que la campagne SPSA et les matchs commencés tiennent les runners ; les deux touchent `engine/src/search.rs`.
- **T-0137** : `regle+coup`, choisie à l'écran le 23 déc. (J-2026-12-23-BK), commitée puis révoquée sur la base du stock, et mise en fin de file, son attendu et son critère écrits avant. Son
  verdict se rend plus tard ; le lot attend ce match, comme L-0090.
- **T-0185** : le test de déterminisme juge les nœuds, pas seulement le coup.

**T-0137 est passée à L-0097** (J-2026-12-27-M) : son code est écrit, elle n'attend plus que des verdicts.

## Revues

### Passe 1 — 2026-12-26

Commits : 3f330e8c..d63ae9aa + arbre de travail 46b124c17484
- Ouvre : rien
