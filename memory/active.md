<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**La file des matchs**, douze jobs chacun : la sonde de T-0127, T-0128, T-0118,
T-0129, T-0131, T-0130, T-0132, T-0124, `echr`, `capp`, `plein`. Elle s'arrête avec la
session : archiver l'ancienne, puis la relancer (son `file.tsv` : J-2026-12-23-BL).

**L-0069, L-0070, L-0071** : les verdicts, dans l'ordre de la file ; T-0128 d'abord
(critère : J-2026-12-23-AH), et la lecture de T-0127 (J-2026-12-23-AM).

**L-0072** : le candidat de T-0135, à l'attic, vérifié en entier (J-2026-12-23-BJ), attend
D-0108 pour son commit ; puis la file, le dernier (J-2026-12-23-BB). T-0136 attend les
verdicts, que ses arbres à la profondeur 16 confronteront (J-2026-12-23-BC).

**À Théo** : le second réseau tourne sur sa carte (T-0114), fin attendue le 24 déc. au
matin ; garder `reseau/b148` jusque-là. Son attendu : J-2026-12-23-AK.

Un critère se lit **en deux temps depuis ADR-0054**, par `tools/mettre-en-commun.sh
--regard`, sauf T-0128. Un match à prolonger passe à 24 dans le `file.tsv`, en tête.

## Prochaines étapes

1. La pull request de la branche ; D-0108 répondue, le candidat de T-0135 en file.
2. Le verdict de chaque match fini ; deux gagnants se composent.
3. Le candidat de T-0137, à vérifier (J-2026-12-23-BK), son match, puis T-0125 ; le
   balayage de mutation, mardi.

**À chaque passation**, `python3 tools/mesure-lot.py extraire <fichier>` garde les
sources de la session (B-0132). Quotas doublés jusqu'au 4 janv. (C-0025).
