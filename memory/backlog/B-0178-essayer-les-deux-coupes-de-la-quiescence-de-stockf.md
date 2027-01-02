<!-- socle: couche=backlog zone=publique -->
# B-0178 — Essayer les deux coupes de la quiescence de Stockfish 19 que le moteur n'a pas : au-delà de la deuxième prise, et l'échange qui ne rejoint pas alpha

> statut : ouvert · origine : J-2027-01-02-G · lu : backlog@ccf8ed19

La quiescence de Stockfish 19 (`edb0d9d`, `src/search.cpp`, étape 6) porte deux coupes que la nôtre n'a jamais eues, hors échec donné, reprise et promotion : au-delà de la deuxième prise, toutes se sautent ; et une prise dont l'échange statique n'atteint pas `alpha − base` se saute, le score montant à `min(alpha, base)`. La nôtre n'a que la valeur brute de la prise (`DELTA_MARGIN`) et l'échange sous −20.

Attendu, confiance faible : −3 à +5 Elo chacune (J-2027-01-02-G).

## Satisfait quand

- [ ] chaque coupe a son verdict à `8+0,08`, ou la raison écrite de ne pas la jouer
