<!-- socle: couche=backlog zone=publique -->
# T-0192 — Apprendre au programme d'entraînement les entrées de menaces, avec ou sans couches, et le confronter au moteur sans carte graphique

> statut : fait · origine : J-2026-12-27-S · besoin : B-0117 · après : T-0191 · lu : backlog@85345a68 · ref : J-2026-12-27-X

`tools/nnue-train` ne connaît que les entrées des pièces, et T-0184 demande ce qu'il ne sait pas faire. Les entrées viennent du moteur, une seule définition pour les deux ; le graphe suit `examples/advanced` de bullet `10e7e82`. La recette
des réseaux sans menaces ne change pas d'un octet. **Rien ne s'entraîne ici** : la séance se prépare une fois la forme choisie (T-0184).

## Fait quand

- [x] un test calcule le graphe de l'entraîneur sur le processeur, poids tirés au sort, et retrouve l'évaluation du moteur sur le fichier quantifié, avec et sans couches
- [x] la passe arrière du même graphe se compile, et un pas d'apprentissage sur processeur fait baisser la perte
- [x] le débit de la préparation des positions par le processeur, contre ce que la carte de Théo consomme
- [x] le programme dit ses options dans son en-tête, et `tools/README.md` aussi
