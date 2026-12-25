<!-- socle: couche=backlog zone=publique -->
# B-0157 — Accélérer le moteur à arbre identique : la compilation guidée par un profil, puis savoir où va le temps d'un nœud

> statut : fait · origine : D-0114 · lu : backlog@a97fc6c3 · ref : ce commit

Deuxième suggestion de la quatrième revue de cap (J-2026-12-24-AZ), retenue par Théo. Le préchargement et les grandes pages ont rendu
× 0,928 et × 0,964 du temps sans un match (J-2026-12-19-P, J-2026-12-22-BL) ; depuis, aucune entrée active ne cherche de vitesse.

**Pourquoi avant le prochain réseau** : la largeur (× 1,127 du temps à 768 unités, B-0022), les menaces (× 1,773, B-0117) et les couches
cachées (D-0093) ont chacune buté sur le temps d'un nœud, pas sur ce que le réseau apprend. Savoir où va ce temps dit laquelle peut
encore gagner, sans une heure de carte. La seule part mesurée du réseau dans un nœud date de 128 unités (J-2026-11-18-CX).

**Attendu**, confiance faible, aucune mesure ne l'appuie : × 0,90 à × 0,97 du temps par la PGO, soit +4 à +16 Elo (F-0015).

## Satisfait quand

- [x] la compilation guidée par un profil a son temps au rejeu, à arbre identique, et entre si elle en rend (ADR-0036)
- [x] la part de chaque poste dans le temps d'un nœud du moteur du jour est au journal, avec le levier qui vient ensuite (J-2026-12-25-G)
- [x] ce levier, les poids alignés et la mise à jour fondue, a son temps sur les runners, et entre s'il en rend (T-0159, J-2026-12-25-K)
