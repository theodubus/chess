<!-- socle: couche=backlog zone=publique -->
# T-0103 — Préparer la séance de B-0148 : les données choisies, les attendus, le script éprouvé en bac à sable

> statut : fait · origine : J-2026-12-22-W · besoin : B-0148 · lu : backlog@3a54c19c · ref : J-2026-12-22-AC

La séance de B-0148, selon le skill `preparer-une-seance`, sur le modèle
de `tools/seance-b139.sh`, dont elle garde la recette ligne pour ligne.

**Tranché avant le script** : deux réseaux possibles, chacun à un levier.
- **n10r16h512f, la tranche de B-0024 seule** (`tools/b24-jobs.tsv`, 191
  jobs appris, 159 607 764 parties, 16 817 294 266 positions, 11,02 G
  gardées, 7,26 passes à 800 superlots) : le volume de n10r16h512e à 3 %
  près, donc l'étiqueteur pour seul levier. C'est la séance, `tout`,
  ~17 h 30 ; le job tenu à l'écart, 49604570372, n'y entre pas.
- **n10r16h512g, la tranche et les 79 jobs de B-0023 à 1 250 nœuds**
  (67 587 902 parties, 7 182 476 895 positions, déjà sur la machine de
  Théo) : ~1,43 fois le volume, donc le volume pour levier contre
  n10r16h512f. Au plus ~+4 Elo de mieux, par la pente de F-0009, moins ce
  que coûte un étiqueteur plus faible de ~15 Elo sur 30 % des données. Il
  ne se fait que si Théo laisse la carte une seconde nuit : le mode
  `deux`, qui l'enchaîne après le premier, déjà poussé.

Le lancement, `pour : humain`, s'ouvre en tâche quand le script est
fusionné ; le relevé et le match suivent.

## Fait quand

- [x] les attendus, la suite et le critère du match au journal, avant le script (J-2026-12-22-AA)
- [x] le script de la séance, sous `tools/`, éprouvé en bac à sable : l'essai, la séance d'un et de deux réseaux, une panne et sa relance, un téléchargement interrompu (J-2026-12-22-AC)
- [x] la tâche de lancement de Théo ouverte, avec ce qu'il doit voir à chaque étape (T-0107)
