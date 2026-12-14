<!-- socle: couche=backlog zone=publique -->
# B-0127 — Mesurer la pendule de Reckless : la stabilité du score et l'instabilité du meilleur coup

> statut : ouvert · origine : J-2026-12-14-P · lu : backlog@56847829

Relevé de T-0064 (J-2026-12-14-P), rang 4 du complément. Notre pendule
(C24, C25) règle son échéance douce par la seule stabilité du meilleur
coup. Reckless (`8d7d1dd`, `src/search.rs`) la règle aussi par :

1. **la stabilité du score** : temps × `max(1,2664 − 0,0416·s, 0,8642)`,
   s le nombre d'itérations de suite à moins de 12 du score moyen ;
2. **l'instabilité du meilleur coup dans l'itération** : temps ×
   `(1,15 + ln(1 + 0,2526·c))`, c les changements de meilleur coup à la
   racine pendant l'itération.

Mesuré : `246a521` « 6.15 +- 4.12 » à `8.0+0.08s`, `781078d` « 4.00 +-
2.68 » à `40.0+0.40s`. L'effondrement du score, voisin, reste à B-0063.

**Attendu**, inférence de confiance faible : +1 à +5 Elo. **Coût** : ~25
lignes et un match ; la pendule ne s'écrante pas au rejeu.

**En variante, après les deux premiers** : jouer tôt un coup unique
(Obsidian, le wiki) ; détecter un coup forcé par une recherche exclue à
la racine (Viridithas ; Reckless `2d0996e`, gagnant puis retiré) ;
donner à l'allocation une forme selon la phase de la partie, comme
`src/timeman.cpp` de Stockfish 19 et le gestionnaire « smooth » de
Leela, que Reckless n'a pas su faire payer (`6d2c815`, « -0.50 +-
1.40 »).

## Satisfait quand

- [ ] la stabilité du score et l'instabilité du meilleur coup, écrites dans la pendule : leur verdict à `8+0,08`, au journal
