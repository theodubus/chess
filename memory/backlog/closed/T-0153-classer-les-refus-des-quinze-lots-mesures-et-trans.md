<!-- socle: couche=backlog zone=publique -->
# T-0153 — Classer les refus des quinze lots mesurés et transmettre au socle le coût du processus

> statut : fait · origine : D-0114 · besoin : B-0132 · lu : backlog@a97fc6c3 · ref : J-2026-12-25-AX

B-0132 demandait dix lots mesurés ; quinze ont leur extrait (`tools/references/b0132-*.tsv`). `tools/mesure-lot.py` rend 2 293 appels,
dont 804 au socle, 35 %, et 1 177 avec la mémoire et les outils de session. Il reste ce qu'un script ne juge pas.

## Fait quand

- [x] chaque refus de ces lots est classé, vraie prise, fausse alerte ou mise en forme, avec sa raison
- [x] le coût par mécanisme contre ses prises est noté par `socle new defect`, pour que Théo l'envoie
