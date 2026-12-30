<!-- socle: couche=backlog zone=publique -->
# B-0173 — Prolonger le θ de la campagne élargie dans sa direction par un seul match, et lire le gradient de chaque campagne SPSA

> statut : ouvert · origine : J-2026-12-28-U · lu : backlog@f53b9c42

Retenu par Théo (D-0133), de la septième revue de cap (J-2026-12-28-R). Le bruit d'une manche de SPSA est indépendant de celui des autres : les produits croisés de leurs déplacements donnent donc le gradient sans lui. Relue ainsi, la campagne élargie, +14,44 ± 1,80, s'est arrêtée en pleine pente : le carré du gradient vaut 0,118 ± 0,036 à sa première moitié et 0,135 ± 0,067 à la seconde.

**Le candidat** : le `θ` d'aujourd'hui plus le déplacement de la première moitié de la campagne, pour ses trente-six grandeurs, borné aux plages. `SEE_PRUNE_MARGIN`, en baisse à quatre campagnes sur quatre, −0,76 ± 0,28 Elo par dix points, en est.

**L'attendu, à 80 %, confiance faible : +3, de 0 à +7.** Le calcul linéaire dit +7,6 ± 3,2, un majorant : il disait +9,8 après la première campagne, et la suivante a rendu +2,11, sur un autre réseau. Relancer une campagne entière sur les mêmes grandeurs ne se défend pas, les deuxième et troisième l'ont montré.

## Satisfait quand

- [x] le `θ` prolongé a son verdict à `8+0,08`, et à `60+0,6` s'il gagne, l'attendu et le critère écrits avant : −3,43 ± 3,63 (J-2026-12-30-C)
- [ ] la prochaine campagne se relève avec son gradient, à côté de son `θ`
