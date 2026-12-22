<!-- socle: couche=backlog zone=publique -->
# B-0021 — Entraîner un réseau à couches cachées

> statut : abandonné · origine : D-0004 · après : B-0020, B-0140 · lu : backlog@8a5a3c25 · ref : D-0093, J-2026-12-21-T

Deuxième axe d'architecture. L'inférence multicouche est écrite dans le
moteur depuis le 2 nov. 2026 et n'a jamais été confrontée à l'entraîneur :
aucun réseau de cette forme n'existe. Marge inconnue.

**Arrêté sur h512 par Théo** (D-0093, la troisième suggestion de la
revue de cap, J-2026-12-21-T). n10r16h512l perdait −65,9 ± 4,7 à temps
égal au rapport des n/s de 0,484 du réseau qui joue, et gagnait
+18,7 ± 3,3 à temps compensé (× 2,07) ; les deux leviers de B-0140
l'ont porté à 0,559, × 1,155. Interpolé entre les deux matchs (~81 Elo
par doublement à cette base), ≈ −49 à 0,559 ; l'équilibre vers 0,85,
encore × 1,52 à trouver, et aucun levier suivant au backlog.
**Condition de réouverture** : un levier mesuré au rejeu (`--nps`) qui
porte le rapport d'un réseau à couches au-dessus de ~0,8 du réseau qui
joue ; le match à temps égal se refait alors, son attendu écrit avant.

## Satisfait quand

- [x] le programme d'entraînement produit un réseau à couches cachées (n10r16h512l, séance C5 : J-2026-12-17-O)
- [x] l'inférence du moteur est confrontée à l'entraîneur sur ce réseau, au critère des autres : écart médian de 15 centièmes au plus, maximal de 50 (requantifié en `i16` × 512, J-2026-12-17-U ; médian 3, maximal 19, J-2026-12-18-L)
- [x] avant son match, la première couche dense saute les entrées nulles (le produit creux de Stockfish 19, `nnz_helper.h`), confrontée en test à la version dense et mesurée au rejeu, ou le journal dit pourquoi pas : jugé sur une inférence dense, le réseau pourrait arrêter l'axe par sa lenteur seule (J-2026-12-14-M) (T-0071 : −18,2 % de temps, l'arbre identique, J-2026-12-17-Y)
- [x] le réseau est mesuré contre le réseau embarqué, son verdict écrit (J-2026-12-18-Y : −65,92 ± 4,73 à temps égal, +18,68 ± 3,33 à temps compensé)
- [ ] embarqué si sa borne basse est au-dessus de zéro, sinon l'axe s'arrête — affiné par D-0086 : perdant à temps égal et gagnant à temps compensé, n10r16h512l ne s'embarque pas et l'axe continue, l'inférence accélérée (B-0140), puis le match à temps égal se refait (J-2026-12-18-Y)
