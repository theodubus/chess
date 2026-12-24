<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**Le socle est en 0.5.0** (#457, D-0111). Un défaut du socle se note par `socle new defect`, plus dans un fichier (D-0112).

**La file des matchs**, dans l'ordre de J-2026-12-24-AL : n10r16h512g (T-0141), T-0149, puis T-0142 à T-0146, T-0124,
`echr`, `capp`, `plein`, T-0135. T-0132 est abandonnée, L-0070 close (J-2026-12-24-AP).

**L-0069, L-0071, L-0072, L-0076** : les verdicts, **en deux temps** (ADR-0054), par `tools/mettre-en-commun.sh --regard`.
Un match à prolonger passe à 24 dans le `file.tsv`, en tête. T-0136 les attend tous.

**L-0075** : n10r16h512g, à 2,85, son critère en J-2026-12-24-K ; garder `reseau/b148` et les données
jusqu'à son verdict.

## Prochaines étapes

1. Le verdict de n10r16h512g (T-0141), puis le prochain réseau proposé à Théo (C-0028). 768 unités : × 1,127 du temps, −5 à
   +8 Elo attendus, sous le seuil de D-0007 (J-2026-12-24-AV).
2. Le verdict de T-0149, puis ceux de la file à mesure.
3. Le balayage de mutation du mardi 29 déc., lu contre l'attendu de J-2026-12-24-AO.
4. Les gagnants se composent ; puis T-0137, et le test de la note à la profondeur 9.

**À chaque passation**, `python3 tools/mesure-lot.py extraire <fichier>` garde les
sources de la session (B-0132). Quotas doublés jusqu'au 4 janv. (C-0025).
