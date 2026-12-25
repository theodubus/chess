<!-- socle: couche=backlog zone=publique -->
# B-0113 — Mesurer le coup nul de Stockfish 19 : sa réduction selon l'écart à bêta, ses nœuds, sa vérification

> statut : ouvert · origine : J-2026-12-14-J · lu : backlog@2ea3edd0

Relevé de T-0063 (J-2026-12-14-J), rang 6. Le coup nul du moteur se
tente à tout nœud, PV compris, si l'évaluation atteint bêta (C33), avec
`R = 3 + d / 3` (C32), sans vérification. Stockfish 19 (`sf_19`, commit `edb0d9db6731`), `src/search.cpp`,
étape 10 :

1. **la réduction croît avec l'écart à bêta** :
   `R = 7 + d / 3 + max((staticEval − β) / 256, 0)` ;
2. **le coup nul aux seuls nœuds de coupure** (`cutNode`), sous la
   condition `staticEval ≥ β − 13·d − 47·improving + 365` ;
3. **la vérification** : dès la profondeur 16, une coupure se confirme
   par une recherche réduite où le coup nul est interdit jusqu'à un ply
   donné (`nmpMinPly`) — une sûreté contre le zugzwang.

**Attendu**, inférence de confiance faible : (1) +1 à +5 ; (2) +0 à +4 ;
(3) ~0 à +2, et seulement à cadence longue, où la profondeur 16 est
courante. **Coût** : ~10 à 40 lignes chacun ; un écran, puis un match
par forme désignée. L'invariant du zugzwang (« le coup nul est interdit
sans pièce autre que pions et roi ») reste tel quel.

**Complément de T-0064** (J-2026-12-14-P) : pas de coup nul quand la
table propose une prise d'au moins un cavalier (Reckless `845f49d`,
« 3.43 +- 2.31 ») ; la réduction +1 quand l'adversaire n'a aucune prise
facile (Berserk `386da56`, « 3.84 +- 3.57 » à 10+0,1, « 2.52 +- 2.02 » à
60+0,6). En réserve : le coup nul contre le score de la table, et
seulement si les deux camps ont des pièces.

**Le second écran** (J-2026-12-23-AG) : la garde par le coup de la table (`nultab`) est
**fermée**, sans effet sur l'arbre ; la réduction sans prise facile part en match
(T-0129) ; `nulr` et `nulcoup` passent en queue. **T-0129 est abandonnée** : −1,92 ± 2,54
(J-2026-12-24-J).

**Le cinquième écran** (J-2026-12-25-AZ) : `nulr` part en match, × 0,976 ; `nulcoup` est **fermée**, × 1,057 sans test gagnant.

## Satisfait quand

- [ ] les trois formes du coup nul : passé à l'écran (skill `passer-a-l-ecran`), l'attendu écrit avant
- [ ] ce que l'écran désigne parmi les trois formes du coup nul : son verdict à `8+0,08`, au journal
