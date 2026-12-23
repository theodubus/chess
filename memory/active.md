<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**L-0065** : T-0113 : `coupures`, ses douze jobs partis, contre la base d'avant T-0111
(J-2026-12-23-K), le dernier à 18 h 17 le 23 déc., fin vers 21 h ; un gagnant se
recompose sur `main` et s'y remesure.

**L-0069** : les sept candidats écrits, douze jobs chacun, un par place rendue, dans
l'ordre T-0123, T-0133, T-0128, T-0118, T-0129, T-0131, T-0124. La file tourne dans le
conteneur de la session (`file.py`, dans `tools/attic/t0121-sonde-second-ecran.patch`) ;
elle compte à l'API ce qui est parti. T-0123 et T-0133 sont commités et révoqués, leur
match écrit (J-2026-12-23-AE, J-2026-12-23-AH) ; les autres se vérifient un à un.

**À Théo** : le second réseau tourne sur sa carte (T-0114), fin attendue le 24 déc. au
matin ; garder `reseau/b148` jusque-là. Son attendu est récrit (J-2026-12-23-AK).

Un critère se juge sur « A LIRE » (F-0022).

## Prochaines étapes

1. T-0128, T-0118, T-0129, T-0131, T-0124 : `tools/verify.sh` en entier, le commit, sa
   révocation, le match écrit, puis la file.
2. Le verdict de `coupures`, puis ceux de T-0123 et de T-0133.
3. T-0125, sa première forme simulée sur la trace de la sonde ; T-0127 à 3+2.
4. Les candidats de T-0130 et T-0132, à écrire.
5. Le crible de mutation de T-0111 (J-2026-12-23-Q), puis le balayage.

**À chaque passation**, `python3 tools/mesure-lot.py extraire <fichier>` garde les
sources de la session (B-0132). Quotas doublés jusqu'au 4 janv. (C-0025).
