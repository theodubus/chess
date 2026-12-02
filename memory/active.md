<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**L-0015 en cours** (JA-0003, D-0052) : T-0027 et T-0028 closes — la
campagne SPSA tourne sur `main` depuis 11 h 53, heure de Paris, run
`46865710405`, huit manches chaînées, fin attendue vers 19 h 15
(J-2026-12-02-M). **T-0029 reste** : le cache des recalculs rend
−2,28 %, IC −2,76 à −1,79 (J-2026-12-02-O), gain démontré ; la rustine
corrigée est à l'attic, prête à entrer. JA-0008 posé hors du lot
(D-0053, D-0054), en parallèle de JA-0004.

## Prochaines étapes

1. T-0029 : appliquer `tools/attic/f2-cache-des-recalculs.patch` sur
   `main`, vérification complète, relecteur sans contexte (plus de 150
   lignes), la ligne de l'attic passée à « entrée dans `main` », T-0029
   close ; puis clore L-0015 (son coût, la feuille de route).
2. La campagne jouée (vers 19 h 15) : relever son `θ` final, ses
   paramètres contre leurs bornes, son coût ; le match contre `main` au
   lot suivant, critère écrit avant (B-0017).
3. JA-0008 : B-0095, puis B-0093 (T-0030, T-0031), avant le prochain
   embarquement ; B-0096 est la série de cet embarquement.
4. À chaque clôture de lot, ne pas commiter le rangement de C-0008@f5cf7dd7
   (J-2026-11-30-W).
