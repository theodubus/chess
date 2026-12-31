<!-- socle: couche=backlog zone=publique -->
# T-0214 — Essayer les seaux de sortie par matériel et par dames, d'abord en ne réapprenant que la sortie d'un réseau existant

> statut : ouvert · origine : J-2026-12-30-Q · besoin : B-0176 · lu : backlog@c7c9ea1e

La sortie est la dernière couche : 8 × 1 024 poids, un sur mille du réseau. D'où une voie bon marché à éprouver avant d'entraîner un réseau entier : partir d'un réseau existant, recopier chacun de ses huit seaux dans ses variantes par dames, puis ne réapprendre que la sortie, sur quelques superlots. *Non vérifié* : que l'entraîneur épinglé sache geler le reste ; sinon, un réseau court entier.

Chaque seau doit voir assez de positions : le compter sur les données avant, le seau mort des seize sorties étant la faute à ne pas refaire.

**Le seuil du compte** (J-2026-12-31-Q) : la séance se propose si le moins fourni des nouveaux seaux voit au moins autant de positions que le moins fourni des huit d'aujourd'hui. Elle vient après le mélange et avant l'entraînement long.

## Fait quand

- [ ] le nombre de positions par seau, compté sur nos données, au journal
- [ ] la voie choisie, l'attendu et le match écrits avant
- [ ] la séance proposée à Théo, ou la raison de ne pas la proposer
