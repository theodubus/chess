<!-- socle: couche=decisions zone=publique -->
# ADR-0053 — tools/ reste hors du balayage hebdomadaire de mutation : un outil se balaie quand on le change

> statut : acceptée · date : 2026-12-22 · ref : B-0080@3d32cdcc, F-0019@ef89d20c, ADR-0035@6330fc82, J-2026-12-22-BH@9642bbd4 · lu : decisions@85e5e63b

## Contexte

Le balayage hebdomadaire ne porte que sur `engine/src/`. La raison écrite
le 15 sept. 2026, « des utilitaires hors ligne, dont la fiabilité se juge
par `crosscheck.sh` », ne tient plus : ce script ne juge que l'arbitre, et
`tools/` porte des tests qui gardent les données d'entraînement et les
campagnes SPSA (B-0080).

Compté le 22 déc. 2026 : 823 mutants sur dix fichiers, dont 180 dans les
cinq qui n'ont aucun test. Un échantillon d'un mutant sur douze des cinq
autres prend 3 s par mutant et laisse 13 survivants sur 52 viables : des
boucles de lancement, des statistiques, des bornes que seule une exécution
éprouve, et une formule, le premier pas de SPSA, testée depuis. Ce n'est donc pas le coût qui en écarte `tools/` : une heure de
runner suffirait.

C'est ce que le balayage hebdomadaire mesure. Il attrape la dérive d'un code
qui change chaque semaine ; ces dix fichiers ont reçu douze changements en deux mois,
et un fichier inchangé rend le même résultat chaque mardi.

## Décision

**`tools/` reste hors du balayage hebdomadaire et de son plafond. Un outil se
balaie quand on le change**, dans le lot qui le change :
`tools/mutants.sh --file tools/src/bin/<outil>.rs`, quelques minutes. On y lit
les survivants des lignes touchées et de ce qui CALCULE — une formule, une
lecture de résultat, un encodage. Ceux d'une boucle de lancement ou d'un
message se laissent, sans se noter : le plafond qu'ADR-0035@6330fc82 emploie pour
cela ne porte que les fichiers du moteur.

## Conséquences

- Rien ne casse si on l'oublie : c'est une règle écrite, pas un code de
  sortie. Le prix est accepté tant qu'aucune faute de ces outils n'a échappé
  à leurs tests ; une seule, vue en usage, rouvre la décision.
- Les scripts shell et Python de `tools/` n'ont pas de mutants : leurs
  auto-tests en tiennent lieu.
- Pour défaire : une entrée par outil dans la matrice de `mutation.yml`, dont
  le chemin est aujourd'hui figé à `engine/src/`, son plafond, et
  `engine/tests/couverture_mutation.rs`.
