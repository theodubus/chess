<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**Le groupe de T-0147 est entré** dans la branche, +7,84 ± 2,59 Elo (J-2026-12-24-AL) : sa pull request à fusionner en
`merge`, puis le balayage de mutation.

**La file des matchs**, sur sa base, dans l'ordre de J-2026-12-24-AL : n10r16h512g (T-0141), T-0149, puis T-0142 à
T-0146, T-0124, `echr`, `capp`, `plein`, T-0135. T-0132 finit sur la base d'avant.

**L-0069 à L-0072, L-0076** : les verdicts, **en deux temps** (ADR-0054), par `tools/mettre-en-commun.sh --regard`.
Un match à prolonger passe à 24 dans le `file.tsv`, en tête. T-0136 les attend tous.

**L-0075** : n10r16h512g, à 2,85, son critère en J-2026-12-24-K ; garder `reseau/b148` et les données
jusqu'à son verdict.

## Prochaines étapes

1. La pull request, le balayage, la file tenue pleine.
2. Au verdict de n10r16h512g : le prochain réseau proposé à Théo (C-0028, T-0141).
3. Les gagnants se composent ; puis T-0137, et le test de la note à la profondeur 9.

**À chaque passation**, `python3 tools/mesure-lot.py extraire <fichier>` garde les
sources de la session (B-0132). Quotas doublés jusqu'au 4 janv. (C-0025).
