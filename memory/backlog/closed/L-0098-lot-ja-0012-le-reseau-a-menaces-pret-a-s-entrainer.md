<!-- socle: couche=backlog zone=publique -->
# L-0098 — Lot JA-0012 : le réseau à menaces prêt à s'entraîner, dans le moteur puis dans l'entraîneur

> statut : fait · origine : J-2026-12-27-S · après : T-0191, T-0192 · lu : backlog@85345a68 · utilisation-début : 56 % @ 2026-12-27T14:00:00Z, 65 % @ 2026-12-28T14:00:00Z · ref : J-2026-12-27-X · utilisation-fin : 80 % @ 2026-12-27T14:00:00Z, 68 % @ 2026-12-28T14:00:00Z

Le moteur et l'entraîneur doivent lire exactement les mêmes entrées : les deux tâches se relisent ensemble. Elles n'attendent ni match ni carte, et la proposition d'entraînement (T-0184) n'attend plus qu'elles une fois les verdicts
des couches et du large lus. **Le risque accepté** : si T-0184 retient une forme sans menaces, ce code attend.

## Revues

### Passe 1 — 2026-12-27

Commits : 1408049c..c776026b
- Ouvre : rien
