<!-- socle: couche=backlog zone=publique -->
# T-0017 — La série de N10r10h512 contre Stockfish bridé à 3190, à 60+0,6

> statut : fait · origine : J-2026-11-30-K · besoin : B-0014 · lu : backlog@b6ba76e3 · ref : J-2026-12-01-A

La série de `force.yml` au niveau 3190, dernière utile de cette échelle :
le moteur de `main` qui porte N10r10h512 (`db60b1d`), 300 parties à
60+0,6, par le skill `situer-le-moteur`. L'attendu, le seuil de
séparation et les entrées sont écrits avant de lancer (J-2026-11-30-K) ;
la relève inscrit la série dans F-0011, et au journal.

## Fait quand

- [x] le run de `force.yml` est lancé avec les entrées de J-2026-11-30-K, et son numéro inscrit au journal (46426355514, échoué à l'installation de Stockfish ; relancé, 46491850378, J-2026-11-30-O)
- [x] la série est relevée (anomalies, avertissements, runner, score, estimation) et confrontée à l'attendu écrit avant (3 250 ± 18, J-2026-12-01-A)
- [x] F-0011 porte la nouvelle estimation, sa série, son runner et sa date ; le `README.md` n'en porte pas le chiffre (J-2026-12-01-A)
