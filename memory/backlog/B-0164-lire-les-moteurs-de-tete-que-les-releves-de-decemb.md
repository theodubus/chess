<!-- socle: couche=backlog zone=publique -->
# B-0164 — Lire les moteurs de tête que les relevés de décembre n'ont pas lus, et leurs tests publiés, gagnés comme perdus

> statut : ouvert · origine : J-2026-12-26-Y · lu : backlog@2f397c4e

Les relevés de T-0063 et de T-0064 ont lu Stockfish 19, Reckless, Berserk, Obsidian et un peu Viridithas. D'autres moteurs forts au code ouvert n'ont jamais été lus ici, et beaucoup
publient leurs tests. Un test perdu chez trois moteurs évite un match ; un test gagné chez deux que nous n'avons pas en désigne un.

**Attendu**, confiance faible : la plupart de leurs techniques sont celles des moteurs déjà lus ; de trois à huit formes neuves, chacune de 0 à +4 Elo.

**Son rang** (D-0123) : une fois nos idées actuelles écrites, T-0180 et T-0137 ; avant B-0117 et B-0099.

## Satisfait quand

- [x] chaque moteur lu au source, à un commit épinglé, et ses techniques confrontées aux nôtres : faite, mesurée et rejetée, jamais essayée (J-2026-12-26-BA)
- [x] les formes jamais essayées rangées par Elo espéré contre coût, et les premières dans la file (J-2026-12-26-BF)
