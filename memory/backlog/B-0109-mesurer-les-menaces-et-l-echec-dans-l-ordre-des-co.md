<!-- socle: couche=backlog zone=publique -->
# B-0109 — Mesurer les menaces et l'échec dans l'ordre des coups tranquilles

> statut : ouvert · origine : J-2026-12-14-J · lu : backlog@2ea3edd0

Relevé de T-0063 (J-2026-12-14-J), rang 2. L'étage des tranquilles
n'ordonne que par l'historique — papillon et continuation à un et deux
plis (`Search::quiet_score`) — et ne sait ni qu'une pièce est attaquée,
ni qu'un coup donne échec.

**La forme de référence**, Stockfish 19 (`sf_19`, commit `edb0d9db6731`), `src/movepick.cpp`,
`MovePicker::score<QUIETS>` : `threatByLesser`, les cases attaquées par
une pièce adverse de moindre valeur (le pion pour cavalier et fou ; les
mineures et le pion pour la tour ; plus la tour pour la dame) ; un
tranquille gagne `20 × valeur` s'il fait fuir sa pièce d'une telle case,
la perd s'il l'y pose ; il gagne 16 384 s'il donne échec sans perdre à
l'échange (`see_ge(m, −75)`). Deux variantes, mesurées chacune.

**Attendu**, inférence de confiance faible : +2 à +8 Elo. **Coût** :
~60 lignes et leurs tests, les attaques par type de pièce adverse
calculées une fois par nœud, à l'étage des tranquilles seulement ;
l'écran au rejeu (l'étage du coupeur, l'arbre), un match par variante.
**Un piège** : `quiet_score` sert aussi la LMR modulée
(`note / LMR_HISTORY_DIVISOR`). Stockfish sépare la note d'ordre de
celle de la LMR (`statScore`) ; ajouter les menaces à la note commune
déplacerait aussi les réductions : elles s'ajoutent à l'ordre seul.

**Complément de T-0064** (J-2026-12-14-P), sur la même carte des
attaques adverses : un bonus au coup qui va, sur une case sûre, attaquer
une pièce plus chère ou non défendue (Reckless `fd0a3d1`, « 2.45 +-
1.78 ») ; un papillon indexé par les menaces, `[camp][départ
attaqué][arrivée attaquée][de][à]` (Berserk `716b009`, « 3.34 +- 3.24 »
à `8.0+0.08s` ; Reckless et Viridithas de même). En réserve : le malus
aux pions-bouclier du roi (Reckless `b14be1f`).

**L'écran commun** (T-0105, J-2026-12-22-AK) ferme trois formes, qui
grossissent l'arbre à la profondeur 12 : la fuite (× 1,027), l'échec
(× 1,033) et le papillon indexé par les menaces (× 1,022). Le bonus au coup
qui attaque une pièce plus chère n'y était pas.

**Relues à la profondeur 16** (T-0154, J-2026-12-25-AD) : la fuite × 1,036, l'échec × 1,021, le papillon par menaces × 1,013. L'arbre ne prédisant pas
l'Elo, elles ne se ferment plus sur lui : elles rejoignent la queue de T-0148, les deux premières en dernier. Leurs verdicts : T-0206.

## Satisfait quand

- [ ] les menaces et le bonus d'échec de l'étage des tranquilles : passé à l'écran (skill `passer-a-l-ecran`), l'attendu écrit avant
- [ ] ce que l'écran désigne parmi les menaces et le bonus d'échec de l'étage des tranquilles : son verdict à `8+0,08`, au journal
