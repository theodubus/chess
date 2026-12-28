<!-- socle: couche=backlog zone=publique -->
# B-0163 — Régler par SPSA les constantes de la recherche que les trois campagnes n'ont jamais touchées

> statut : fait · origine : J-2026-12-26-U · lu : backlog@369b265f · ref : J-2026-12-28-A

Trois campagnes ont réglé les treize mêmes grandeurs : +10,15, +2,11, puis +1,26 ± 1,86 (J-2026-12-22-BE). Elles sont à leur plateau ; le reste de la recherche n'y a jamais
été exposé, parce que ses constantes sont des entiers de petite plage, que SPSA règle mal (J-2026-12-02-I). La réduction du coup nul, le bonus aux nœuds de coupure, le malus de
l'historique, le poids de chaque historique et de chaque table de correction gardent la valeur d'un autre moteur, ou celle d'un seul match.

**Le remède** : exprimer ces grandeurs en fractions, 1/1024 de pli pour les réductions, puis les régler ensemble. SPSA coûte autant de parties pour trente-six paramètres que
pour treize : il perturbe tout à la fois. Son prix est le bruit de chacun, que la campagne écrit avant.

**Ce qu'elle ouvre aussi** : des termes que Stockfish 19 porte et que le moteur n'a pas entrent à zéro, et la campagne en cherche le signe — la réduction quand la position se
dégrade, quand le coup de la table capture, aux nœuds de la variante principale, selon la correction de l'évaluation ; le coup nul selon l'écart à bêta. L'écran en a fermé plusieurs
sur l'arbre seul (J-2026-12-23-AG), et l'arbre ne prédit pas l'Elo (C-0017@ce90b6f7).

**Attendu**, confiance faible : +5 Elo, de 0 à +12.

## Satisfait quand

- [x] la campagne jouée, son coût et le déplacement de chaque grandeur au journal (J-2026-12-27-D)
- [x] son `θ` mesuré en match contre `main`, l'attendu et le critère écrits avant, et son verdict (J-2026-12-27-AD, J-2026-12-28-A)
