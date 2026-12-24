<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**Le groupe de T-0147 est dans `main`** (#454, J-2026-12-24-AO) ; trois trous de test de l'extension négative fermés ensuite, à arbre
identique.

**La file des matchs**, sur sa base, dans l'ordre de J-2026-12-24-AL : n10r16h512g (T-0141), T-0149, puis T-0142 à T-0146, T-0124,
`echr`, `capp`, `plein`, T-0135. T-0132 est abandonnée, L-0070 close (J-2026-12-24-AP).

**L-0069, L-0071, L-0072, L-0076** : les verdicts, **en deux temps** (ADR-0054), par `tools/mettre-en-commun.sh --regard`.
Un match à prolonger passe à 24 dans le `file.tsv`, en tête. T-0136 les attend tous.

**L-0075** : n10r16h512g, à 2,85, son critère en J-2026-12-24-K ; garder `reseau/b148` et les données
jusqu'à son verdict.

## Prochaines étapes

1. **La mise à jour du socle**, demandée par Théo pour la session suivante (J-2026-12-24-AO), la file relancée d'abord.
2. Le balayage de mutation lu contre l'attendu de J-2026-12-24-AO.
3. Au verdict de n10r16h512g : le prochain réseau proposé à Théo (C-0028, T-0141).
4. Les gagnants se composent ; puis T-0137, et le test de la note à la profondeur 9.

**À chaque passation**, `python3 tools/mesure-lot.py extraire <fichier>` garde les
sources de la session (B-0132). Quotas doublés jusqu'au 4 janv. (C-0025).
