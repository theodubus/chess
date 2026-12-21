<!-- socle: couche=backlog zone=publique -->
# B-0115 — Mesurer les raffinements de second rang de Stockfish 19, chacun sous +3 Elo estimés

> statut : ouvert · origine : J-2026-12-14-J · lu : backlog@2ea3edd0 · réserve : second rang du relevé T-0063 (J-2026-12-14-J) : chaque raffinement y est estimé sous +3 Elo ; déclencheur : la clôture de B-0114, le dernier besoin de JA-0009, où ils passent à l'écran et ce qu'il désigne y entre à son rang · trié : L-0056

Relevé de T-0063 (J-2026-12-14-J), second rang. Des raffinements de
Stockfish 19 (`sf_19`, commit `edb0d9db6731`), `src/search.cpp`, chacun estimé sous +3 Elo (inférence, confiance
faible), chacun de quelques lignes :

1. **la réduction itérative interne** aux seuls nœuds PV et de coupure,
   dès la profondeur 6, jamais sur la variante de l'itération d'avant
   (étape 11, `followPV`) — la nôtre agit partout dès 4 (C34) ;
2. **la coupure par la table** : aucune quand le compteur des cinquante
   coups dépasse 96 (l'interaction du graphe et de l'historique) ; un pli
   de plus exigé d'une borne qui coupe par le haut ; le type de nœud
   exigé sous la profondeur 5 (étape 6) ;
3. **la petite ProbCut par la table** : une borne basse ≥ β + 428,
   trouvée à `ttDepth ≥ depth − 4`, rend β + 428 (étape 13) — distincte
   de ProbCut, fermée à l'écran (B-0029) ;
4. **l'ajustement a posteriori de la profondeur** selon la réduction du
   parent (`priorReduction`) et le drapeau `opponentWorsening` ;
5. **la suite des singulières** : l'extension négative à −3 et aux nœuds
   de coupure (C47 l'a prise à −1, quand la table promet la coupure) ;
   la profondeur minimale à 6 + `ttPv` ; la garde `is_shuffling` ;
6. **l'aspiration** qui raccourcit la profondeur après un échec par le
   haut (`failedHighCnt`), et dont la fenêtre suit la variance du score
   de la racine (`meanSquaredScore`) ;
7. **la quiescence** qui ne cherche plus que deux captures hors
   recapture (`moveCount > 2`), et dont la futilité relève le meilleur
   score au lieu de sauter seulement ;
8. **la correction de continuation à quatre plis** (`correction_value`)
   et la correction apprise au multi-cut.

Un écran peut en désigner un : il remonte alors dans JA-0009, à son
rang.

**Complément de T-0064** (J-2026-12-14-P), de second rang lui aussi :
l'aspiration resserrée par la stabilité (Reckless `4192617`) ; la
futilité inverse bloquée par un coup de table mal noté (Berserk) ; les
élagages de la boucle coupés en finale de pions (Obsidian) ; trois coups
au plus en quiescence (Obsidian `e0c2b3a`) ; la futilité des mauvaises
captures (Reckless `43c3fec`) ; la coupure par la table sur les enfants
(ETC, Plaat et al.) ; les coups de la racine classés par leur résultat
de l'itération précédente ; deux coups nuls de suite interdits ; trois
corrections de l'évaluation (par seau des cinquante coups, signée, par
les pièces majeures).

## Satisfait quand

- [ ] chacun des huit raffinements de second rang : passé à l'écran (skill `passer-a-l-ecran`), l'attendu écrit avant
- [ ] ce que l'écran désigne parmi chacun des huit raffinements de second rang : son verdict à `8+0,08`, au journal
