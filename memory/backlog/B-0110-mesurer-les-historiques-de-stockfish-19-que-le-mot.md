<!-- socle: couche=backlog zone=publique -->
# B-0110 — Mesurer les historiques de Stockfish 19 que le moteur n'a pas

> statut : ouvert · origine : J-2026-12-14-J · lu : backlog@2ea3edd0

Relevé de T-0063 (J-2026-12-14-J), rang 3. Le moteur tient un papillon
de 64 × 64 sans camp, la continuation sachant les deux coups précédents,
un bonus au coupeur et un malus aux tranquilles cherchés avant lui (C49),
bornés par la gravité (n° 23). Stockfish 19 (`sf_19`, commit `edb0d9db6731`) en tient d'autres, lus dans
`src/search.cpp` (`update_all_stats`, `update_quiet_histories`,
`update_continuation_histories`, étapes 5, 6 et 23), `src/movepick.cpp`
et `src/history.h` :

1. **l'historique de pions** (`sharedHistory.pawn_entry`) : la note
   d'une pièce et de sa case d'arrivée sachant la structure de pions,
   dans l'ordre (× 2), l'élagage et la LMR ;
2. **la continuation à trois, quatre et six plis** dans l'ordre, et
   jusqu'à six dans la mise à jour, chacune son poids ;
3. **l'historique des plis proches de la racine** (`lowPlyHistory`,
   ply < 5) ;
4. **le papillon par camp** (`mainHistory[us]`) ;
5. **le bonus au coup adverse précédent quand le nœud échoue par le
   bas** (« prior countermove ») ;
6. **le bonus par la différence d'évaluation statique** au coup adverse
   précédent (« use static evaluation difference ») ;
7. **à une coupure par la table**, le bonus au tranquille de la table et
   le malus au coup adverse joué tôt ;
8. **les règles de mise à jour** : le bonus accru quand le meilleur coup
   est celui de la table et selon le nombre de coups cherchés, le malus
   qui décroît coup après coup.

**Attendu**, inférence de confiance faible : +1 à +6 Elo chacun, au plus
~+10 ensemble — les historiques se recouvrent. **Coût** : ~30 à 80
lignes chacun ; un écran commun, chaque forme derrière une variable
d'environnement (la méthode des sondes du n° 23), puis un match par
forme désignée ; les gagnants composés ensuite, comme C71.

**Complément de T-0064** (J-2026-12-14-P) : la continuation séparée
selon que le coup était une capture (Berserk `f2aaf92`, « 2.24 +- 1.80 »
à 10+0,1, « 2.15 +- 1.73 » à 60+0,6) ; pas de bonus au coupeur trivial,
le premier tranquille à faible profondeur (Berserk `3e475ed`, « 2.05 +-
1.85 », « 8.11 +- 4.49 » à 60+0,6) ; un pli de bonus en plus quand la
coupure dépasse β d'une marge. En réserve : deux papillons moyennés et
la gravité calculée sur la somme des continuations (Viridithas).

**L'écran commun** (T-0105, J-2026-12-22-AK) retient le saut d'évaluation,
la coupure par la table et la coupure triviale, que T-0110 mesure ensemble.
Il ferme, sans un nœud de gagné ou avec un arbre plus gros : le papillon par
camp, l'historique de pions, la continuation à trois, quatre et six plis, le
bonus au coup adverse d'un nœud qui échoue par le bas, le pli de bonus au-delà
de `bêta`. Restent sans écran l'historique des plis proches de la racine et
la continuation séparée selon que le coup capture.

**Leur match** (T-0110, J-2026-12-22-BM) : −8,01 ± 2,74 Elo, elles n'entrent
pas. À réductions tenues (J-2026-12-22-BP), le saut d'évaluation et la coupure
par la table n'apportent aucun ordre et se ferment ; la coupure triviale garde
× 0,969 de l'arbre et part en match seule (T-0118).

**Le premier verdict de la file** : la continuation séparée selon que le coup précédent capturait (T-0146) perd, −3,74 ± 2,56 (J-2026-12-26-N), et se ferme. Restent
en match les quatre formes de T-0172, dont T-0206 porte les verdicts ; l'historique des premiers plis est abandonné, −0,74 ± 3,65 (J-2026-12-28-C).

## Satisfait quand

- [ ] chacun des huit historiques : passé à l'écran (skill `passer-a-l-ecran`), l'attendu écrit avant
- [ ] ce que l'écran désigne parmi chacun des huit historiques : son verdict à `8+0,08`, au journal
