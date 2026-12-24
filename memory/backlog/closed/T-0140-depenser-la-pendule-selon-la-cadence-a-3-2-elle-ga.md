<!-- socle: couche=backlog zone=publique -->
# T-0140 — Dépenser la pendule selon la cadence : à 3+2 elle garde 30 % au coup 33, contre 22 % à 8+0,08

> statut : fait · origine : J-2026-12-24-C · besoin : B-0131 · lu : backlog@77b76163 · ref : J-2026-12-24-AF

À `180+2`, mesuré (J-2026-12-24-C) : 53 à 56 s au coup 33, 42 s au coup 50, 85 % du temps reçu dépensé,
contre ~90 % à `8+0,08`. Notre pendule est sans échelle (B-0131) ; ses échéances douces comptent des
itérations stables, et une recherche plus profonde en aligne davantage : *mécanisme supposé*.

1. **La trace d'abord** : le protocole de J-2026-12-23-AF (`tools/attic/t0122-sonde-allocation.patch`) à
   3+2, assez de coups pour refaire à cette cadence les quatre probabilités de J-2026-12-23-AJ. Si elles
   sont celles de `8+0,08`, les échéances sont justes aux deux cadences et la tâche se ferme là.
2. **La forme ensuite**, simulée sur cette trace : les échéances douces, ou le budget, selon la pendule
   restante, bornées pour rendre à `8+0,08` l'allocation en place.
3. **Le match à la cadence visée**, la plus longue où un verdict s'obtient, et un contrôle à `8+0,08`.

Elle passe devant T-0125, la règle ayant été écrite avant la mesure (J-2026-12-23-AM).

**La lecture, précisée avant la trace** (J-2026-12-24-Q) : l'arrêt à 180 minutes surreprésente les débuts
de partie, où un coup change davantage. Les probabilités se lisent aussi par tranche de demi-coups,
pondérées par les tranches de la référence ; si les deux lectures se contredisent, celle-ci décide.

## Fait quand

- [x] les probabilités qu'un coup change à 3+2, au journal, contre celles de `8+0,08` (J-2026-12-24-AF)
- [x] le verdict de la forme à la cadence qu'elle vise, l'attendu et le critère écrits avant, ou sa fermeture par la trace (J-2026-12-24-AF)
