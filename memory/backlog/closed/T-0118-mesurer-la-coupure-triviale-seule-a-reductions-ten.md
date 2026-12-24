<!-- socle: couche=backlog zone=publique -->
# T-0118 — Mesurer la coupure triviale seule, à réductions tenues

> statut : fait · origine : J-2026-12-22-BP · besoin : B-0110 · lu : backlog@598dff9c · ref : J-2026-12-24-AB

`trivial`, la seule des trois formes de T-0110 dont le gain d'arbre survit
quand la réduction moyenne de la LMR est tenue : la coupure du premier
tranquille, jusqu'à la profondeur 4, ne donne plus de bonus, et la note que
lit la LMR est relevée de 2 050 pour compenser. × 0,969 de l'arbre (0,949 à
0,987) à 2,430 plis de réduction contre 2,439 (J-2026-12-22-BP). Le code de la
forme est dans `tools/attic/t0110-historiques.patch` (`is_trivial_cut`).

**L'attendu** : −2 à +4 Elo à 80 %, confiance faible : l'arbre vaut au plus +5
(F-0015), et trois formes ont été lues contre un seuil, donc une part peut être
un tirage. **Le critère**, celui d'une technique ajoutée : borne basse « A
LIRE » au-dessus de zéro, aucun job ne le contredisant. À ± 2,6 sur douze jobs,
un vrai +2 ne se voit qu'une fois sur trois : elle passe après les candidats de
L-0065. **Avant** : le décalage se remesure sur la base d'alors, l'échange des
tranquilles (T-0112) et l'ordre des perdantes (T-0111) changeant qui la LMR
réduit.

**Le premier regard** (ADR-0054), douze jobs : +2,42 ± 2,61, entre les seuils, donc douze de plus
(J-2026-12-24-J). **Le second**, sur les vingt-quatre : +2,90 ± 1,84, adoptée (J-2026-12-24-AB) ; elle entre
avec son groupe, T-0147.

## Fait quand

- [x] le candidat rejoué sur la base du jour, à réductions tenues à 0,02 pli près ; au-dessus de × 0,985, elle se ferme sans match : × 0,977 à 2,452 plis contre 2,462 (J-2026-12-23-Q)
- [x] sinon son verdict à `8+0,08`, l'attendu et le critère écrits avant : +2,90 ± 1,84, adoptée au second regard (J-2026-12-24-AB)
