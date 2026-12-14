<!-- socle: couche=backlog zone=publique -->
# T-0063 — Écrire le relevé des techniques connues que le moteur n'a jamais essayées, chacune avec sa marge et son coût

> statut : fait · origine : J-2026-12-14-G · besoin : B-0098 · lu : backlog@7e5f3242 · ref : ce commit

Un document, sans carte ni runner : les techniques de recherche,
d'évaluation, de gestion du temps et d'entraînement que portent les
moteurs de tête ou que la littérature décrit, **lues dans leur source à
la version qu'on cite** (« L'outil ne sait pas le faire » se lit dans
son source), confrontées à ce que le moteur a déjà : le code
d'`engine/src/`, et les rustines de `tools/attic/README.md` avec leur
verdict. Pour chacune jamais essayée : ce qui la décrit, la marge
estimée et sa confiance, le coût (code, écran, match, carte), et son
rang. Celles déjà essayées et rejetées ne s'y redisent pas : elles sont
à B-0097. Un relevé, pas un essai : celles qui valent le coup entrent
au backlog à leur rang, les autres s'écartent avec leur raison. Il peut
avancer pendant que la carte de Théo ou les runners travaillent
(D-0076).

## Fait quand

- [x] le relevé est écrit, chaque technique avec sa source lue, sa marge estimée et son coût
- [x] celles qui valent le coup sont au backlog à leur rang, les autres écartées avec leur raison
