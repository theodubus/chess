<!-- socle: couche=backlog zone=publique -->
# B-0131 — Mesurer la pendule selon la cadence et le temps restant : le blitz avec incrément, et la partie longue à court de temps

> statut : ouvert · origine : J-2026-12-15-A · lu : backlog@b1ea301d

Théo, le 15 déc., au retour des premières parties sur Lichess (B-0103,
J-2026-12-15-A) : en blitz 3+2 et 5+3, le moteur dépense son temps plus
tôt que ses adversaires, « 55 s contre 141 s au coup 33 », à une cadence
où sa pendule n'a jamais été mesurée. Théo, le 15 déc. au soir
(C-0019) : jouer différemment selon le temps fait partie des
améliorations nécessaires pour bien jouer à toutes les cadences.

**Notre pendule est sans échelle** (`engine/src/search.rs`,
`time_budget_ms` et `deadlines_ms`) : un budget de `restant / 12 +
incrément / 2`, une échéance douce par classe de stabilité (1,825 à
0,257 budget, C25) et une dure à trois budgets (C24). Les trois ont été
mesurés à `8+0,08` seulement (C24, C25), le diviseur douze aussi, contre
trente ; C26 borne la dure quand `movestogo` est annoncé (`40/8`). La
même fraction de ce qui reste se dépense donc à toute cadence, en
ouverture comme en finale, et la pendule tend vers six incréments
restants quand la dépense suit le budget.

**Stockfish 19** (`src/timeman.cpp` du tag `sf_19`, lu le 15 déc.) règle
la sienne sur le temps : un horizon de cinquante coups ; un
coefficient fixé au premier coup de la partie par `0,3272 ·
log10(temps restant + 49 incréments − la marge) − 0,4141`, donc par la
cadence ;
des constantes d'optimum et de maximum affines en `log10` du temps
restant en secondes, et bornées, recalculées à chaque coup ; un optimum qui croît
avec le ply de la partie en `(ply + 3,23)^0,469` ; un quart de plus
quand `Ponder` est actif. L'arithmétique des deux formules, au premier
coup : notre budget vaut 8,9 % de la pendule à 3+2 comme à `8+0,08` ;
l'optimum de Stockfish 19, 3,9 % à 3+2 (4,9 % avec `Ponder`) et 2,3 % à
`8+0,08`. C'est une allocation, pas une dépense : les deux moteurs
dépensent moins que leur budget quand le coup est stable, et
l'arithmétique seule ne dit pas laquelle joue mieux.

**Ce qui est à mesurer** :

1. le mécanisme, avant l'Elo : la pendule restante et le temps dépensé
   par numéro de coup, les nôtres et ceux de l'adversaire, à 3+2 et 5+3
   — contre notre
   jumeau, par `match.yml` avec `sonde : oui` (journaux de cutechess) et
   le lecteur de `tools/attic/c26-sonde-controle.patch`, qui s'applique
   sur `main` ; et sur les PGN de Lichess (leurs commentaires `%clk`)
   quand B-0103, en pause depuis le 15 déc., les aura donnés ;
2. la partie longue à mort subite avec incrément, quand il reste peu de
   temps : la profondeur atteinte, coup par coup, quand la pendule est
   tombée vers six incréments ;
3. si une allocation selon la cadence ou le temps restant s'écrit (la
   forme de Stockfish 19 en est une), son verdict contre la pendule en
   place, **à la cadence qu'elle vise** : une formule qui dépend du
   temps ne se juge pas à une seule cadence, et `1+0,01` ne tranche
   rien (ADR-0029).

**Ce qui le porte** : la mesure, à cadence longue, d'où JA-0005. La
pendule est aussi l'objet de B-0127 (la stabilité du score et
l'instabilité du coup, à `8+0,08`), qui modifie les mêmes échéances
douces : un verdict de ce besoin-ci se prend sur la pendule que B-0127
laisse, et sa mesure du mécanisme, elle, n'attend pas. La forme selon
la phase de la partie reste une variante de B-0127.

**Le budget** (F-0014, F-0016) : +5 Elo ≈ 11 900 parties. À `30+0,3`,
un job en tient ~700 (F-0016, déduit) ; à 3+2, une partie dure environ six fois plus,
d'où ~120 par job, déduit, jamais mesuré : un verdict à 3+2 sur un
petit effet demande de l'ordre de cent jobs, au-delà des soixante que le
livre tient (F-0018). La cadence du verdict est donc la plus longue où
il s'obtient encore (ADR-0029), à écrire avant de lancer. **Attendu** :
aucun, l'arithmétique ne le donne pas, et le signe se mesure.

**La mesure du mécanisme sort de l'attente de JA-0005** (D-0105) : T-0127, à 3+2,
contre notre jumeau.

## Satisfait quand

- [x] le temps dépensé et la pendule restante par numéro de coup, à 3+2 ou 5+3, mesurés contre notre jumeau, et contre les adversaires de Lichess si les PGN de B-0103 sont là : au journal (à 3+2, J-2026-12-24-C ; pas de PGN, B-0103 en pause)
- [ ] ce que fait la pendule en partie longue à mort subite quand il reste peu de temps : mesuré, au journal
- [x] si une allocation selon la cadence ou le temps restant est écrite : son verdict à la cadence qu'elle vise, au journal ; sinon, la raison de n'en écrire aucune (aucune : seize budgets simulés sur la trace à 3+2 ne gagnent pas +0,5 point d'accord, J-2026-12-24-AG ; T-0149 mesure l'incrément entier, à toute cadence)
