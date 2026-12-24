<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**La file des matchs**, douze jobs chacun : la sonde de T-0127, T-0128, T-0118,
T-0129, T-0131, T-0130, T-0132, T-0124, `echr`, `capp`, `plein`, T-0135. Elle s'arrête avec la
session : la relancer (son `file.tsv` : J-2026-12-23-BL, plus T-0135, J-2026-12-24-B).

**L-0069, L-0070, L-0071** : les verdicts, dans l'ordre de la file ; T-0128 d'abord
(critère : J-2026-12-23-AH), et la lecture de T-0127 (J-2026-12-23-AM).

**L-0072** : T-0135 est en file (`286a67df`) ; T-0136 attend les verdicts (J-2026-12-23-BC).

**L-0074** : l'écran de T-0139 tourne depuis 1 h 24, à lire à sa règle (J-2026-12-23-BN).

**À Théo** : le second réseau tourne sur sa carte (T-0114), fin attendue le 24 déc. au
matin ; garder `reseau/b148` jusque-là. Son attendu : J-2026-12-23-AK.

Un critère se lit **en deux temps depuis ADR-0054**, par `tools/mettre-en-commun.sh
--regard`, sauf T-0128. Un match à prolonger passe à 24 dans le `file.tsv`, en tête.

## Prochaines étapes

1. **Le lot fini, une passation manuelle : la session suivante met à jour le socle**, à la
   demande de Théo (J-2026-12-24-B).
2. Le verdict de chaque match fini ; deux gagnants se composent.
3. Le match de T-0137, vérifié en entier, puis T-0125 ; le balayage de mutation, mardi.

**À chaque passation**, `python3 tools/mesure-lot.py extraire <fichier>` garde les
sources de la session (B-0132). Quotas doublés jusqu'au 4 janv. (C-0025).
