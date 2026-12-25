<!-- socle: couche=backlog zone=publique -->
# B-0070 — Remesurer l'AVX-512 au réseau plus large

> statut : fait · origine : J-2026-11-18-BD · après : B-0013 · priorité : basse · lu : backlog@6e7fa681 · réserve : retenue, priorité basse : la couche cachée est passée de 128 à 512 unités depuis la mesure du 6 oct., mais les boucles chaudes sont écrites à la main en AVX2 (ADR-0039) et un binaire `x86-64-v4` ne les touche pas : le gain demande une voie AVX-512 écrite, qui croît avec la largeur ; la plupart des runners récents auraient l'AVX-512, d'après leur modèle (F-0017) ; déclencheur : B-0022 tranché, le réseau plus large que 512, ou la clôture de JA-0004 : la vitesse d'une voie AVX-512 se mesure alors au réseau qui joue · trié : L-0056 · ref : J-2026-12-21-AL, J-2026-12-25-G

**Retenue au tri de B-0065** (T-0094, J-2026-12-21-AL) : retenue, priorité basse : la couche cachée est passée de 128 à 512 unités depuis la mesure du 6 oct., mais les boucles chaudes sont écrites à la main en AVX2 (ADR-0039) et un binaire `x86-64-v4` ne les touche pas : le gain demande une voie AVX-512 écrite, qui croît avec la largeur ; la plupart des runners récents auraient l'AVX-512, d'après leur modèle (F-0017) ; déclencheur : B-0022 tranché, le réseau plus large que 512, ou la clôture de JA-0004 : la vitesse d'une voie AVX-512 se mesure alors au réseau qui joue.

Le 6 oct. 2026, à 128 unités, un binaire `x86-64-v4` (AVX-512) n'a rien
rendu contre le binaire AVX2 : × 0,95 de nœuds par seconde, plus rapide
sur 6 paires sur 20 seulement, l'arbre identique (J-2026-11-18-BD).
L'inférence, courte à 128 unités, était l'explication avancée, « à
remesurer si la couche cachée s'élargit » ; elle a 256 unités aujourd'hui,
et le réseau à 512 attend son embarquement (B-0013). Un troisième binaire
ne démarre pas sur les runners EPYC 7763, sans AVX-512 ; et un SIMD écrit
à la main passe par ADR-0039.

## Satisfait quand

- [x] l'agent a décidé de la tester ou de l'abandonner, marge contre coût (D-0021)
- [x] si testée : la vitesse à arbre identique, au réseau qui joue (une voie écrite à la main, `tools/attic/t0156-leviers-mise-a-jour.patch` : × 1,028 du temps au conteneur, J-2026-12-25-G)
