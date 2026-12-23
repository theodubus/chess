<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**L-0065** : T-0113 : `coupures`, ses douze jobs partis, contre la base d'avant T-0111
(J-2026-12-23-K), le dernier attendu vers 20 h 52 le 23 déc. ; un gagnant se recompose sur
`main` et s'y remesure.

**L-0069** : les candidats écrits des deux écrans, douze jobs chacun, un par place rendue.
T-0123 est parti (fin vers 21 h 5), T-0133 commence ; T-0128 et T-0118 sont commités et
révoqués ; T-0129, T-0131 et T-0124 restent à vérifier. Les SHA et l'ordre de la file, qui
s'est arrêtée avec la session : J-2026-12-23-AN.

**T-0127** : sa sonde est commitée et révoquée, deux jobs à `180+2` à mettre en file
(J-2026-12-23-AM).

**À Théo** : le second réseau tourne sur sa carte (T-0114), fin attendue le 24 déc. au
matin ; garder `reseau/b148` jusque-là. Son attendu est récrit (J-2026-12-23-AK).

Un critère se juge sur « A LIRE » (F-0022).

## Prochaines étapes

1. La pull request #444, puis la file des matchs relancée avant 20 h 50 (J-2026-12-23-AN).
2. T-0129, T-0131, T-0124 : `tools/verify.sh` en entier, le commit, sa révocation, la file.
3. Le verdict de `coupures`, puis ceux de T-0123 et de T-0133.
4. T-0130 et T-0132, écrits : les confronter à leur variante, puis de même.
5. T-0125 derrière eux (J-2026-12-23-AN).
6. Le crible de mutation de T-0111 (J-2026-12-23-Q), puis le balayage.

**À chaque passation**, `python3 tools/mesure-lot.py extraire <fichier>` garde les
sources de la session (B-0132). Quotas doublés jusqu'au 4 janv. (C-0025).
