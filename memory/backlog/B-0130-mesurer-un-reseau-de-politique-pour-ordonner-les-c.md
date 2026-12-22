<!-- socle: couche=backlog zone=publique -->
# B-0130 — Mesurer un réseau de politique pour ordonner les coups près de la racine

> statut : ouvert · origine : J-2026-12-14-R · lu : backlog@db6d0e82 · réserve : relevé de T-0064, repris sur la question de Théo (J-2026-12-14-R) : un réseau neuf à entraîner sur la carte, d'un coût d'inférence que seuls les nœuds profonds amortissent ; marge inconnue ; déclencheur : la clôture de JA-0004, les axes d'architecture jugés · trié : L-0056

Relevé de T-0064 (J-2026-12-14-P), écarté comme « d'un autre
paradigme », repris sur la question de Théo (J-2026-12-14-R). La
recherche de Leela entière (PUCT, un grand réseau par nœud) perd sur
processeur : la liste CCRL 40/15 donne Lc0 0.28.0 sur quatre cœurs à
3 443, contre 3 627 à 3 649 pour Stockfish 18, Reckless, Obsidian,
Viridithas et Berserk sur les mêmes quatre cœurs (lue le 14 déc. 2026 ;
version de Leela ancienne). La part qui peut se greffer sur notre
recherche est l'**ordre des coups par un réseau de politique**, seulement
aux nœuds assez profonds pour amortir une inférence (près de la racine,
où les nœuds sont rares), comme la *Neural MoveMap* (Maastricht) l'a
essayé.

**Attendu** : inconnu, confiance très faible. **Coût** : le plus lourd
du relevé : un réseau neuf, ses données (le coup joué par la recherche),
une séance sur la carte, son inférence dans le moteur. La première
étape est de lire ce qui a été tenté ailleurs, et de compter les nœuds
où l'inférence s'amortirait.

## Satisfait quand

- [ ] ce qui a été tenté ailleurs, lu, et la part des nœuds où une inférence s'amortirait, comptée au rejeu : la décision de continuer ou d'abandonner, au journal
