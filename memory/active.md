<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**La file des matchs** : T-0118 prolongé à 24, puis n10r16h512g (T-0141, `1c275e1e` contre `c04af2a7`,
douze), la trace de T-0140 (`0548eae0` contre `09f19b83`, quatre, `1+0.01`, 2 parties, `oui`), et la suite
de J-2026-12-23-BL et J-2026-12-24-F : T-0131, T-0130, T-0132, T-0124, `echr`, `capp`, `plein`, T-0135.
Archiver la session d'avant, puis la relancer.

**L-0069 à L-0072** : les verdicts, dans l'ordre de la file, **en deux temps** (ADR-0054),
par `tools/mettre-en-commun.sh --regard`. Un match à prolonger passe à 24 dans le
`file.tsv`, en tête. T-0136 les attend tous.

**L-0075** : le match de n10r16h512g, à 2,85, son critère en J-2026-12-24-K ; garder `reseau/b148`
et les données jusqu'à son verdict.

**L-0074, L-0076** : les cinq formes du quatrième écran, T-0142 à T-0146, sont écrites, à l'arbre de leur
variante, leurs matchs écrits (J-2026-12-24-O) ; `tools/verify.sh` en entier sur chacune, puis commit,
révocation, un seul push, et la fin de la file.

## Prochaines étapes

1. Le verdict de T-0131, puis de chaque match fini ; deux gagnants se composent.
2. Commiter T-0142 à T-0146 vérifiés ; T-0137, quand la file atteint `plein`.
3. La trace de T-0140 lue à la règle de J-2026-12-24-N, avant T-0125.

**À chaque passation**, `python3 tools/mesure-lot.py extraire <fichier>` garde les
sources de la session (B-0132). Quotas doublés jusqu'au 4 janv. (C-0025).
