<!-- socle: couche=backlog zone=publique -->
# B-0129 — Mesurer le mépris de la nulle contre des adversaires classés

> statut : ouvert · origine : J-2026-12-14-R · lu : backlog@db6d0e82 · réserve : contre notre jumeau il ne se mesure pas, seul classes.yml le verrait ; la série de B-0145 a rendu ± 20 Elo (F-0011), quatre fois l'effet attendu au plus : aucune série tenable ne le verrait ; déclencheur : un tournoi contre des adversaires nettement plus faibles, ou une mesure absolue à ± 5 · trié : L-0085

Relevé de T-0064 (J-2026-12-14-P), laissé sans besoin puis mis en
réserve sur la question de Théo (J-2026-12-14-R). Leela (`33195d5`,
`src/search/classic/params.cc`) règle sa valeur de la nulle selon
l'adversaire : `contempt`, `draw-score`, le recalibrage du WDL
(`wdl-calibration-elo`, `wdl-draw-rate-target`). Le moteur rend 0 pour
toute nulle. Contre un adversaire plus faible, refuser une nulle égale
gagne des points ; contre un plus fort, la rechercher en sauve.

**Attendu**, inférence de confiance très faible : 0 contre notre jumeau
(un match symétrique ne le voit pas) ; 0 à +5 sur une liste de
classement, où les adversaires sont de forces diverses. **Coût** : ~20
lignes et une option UCI ; la mesure passe par des séries de
`classes.yml` avec et sans, contre les mêmes adversaires classés.

## Satisfait quand

- [ ] la valeur de la nulle réglable, et deux séries de `classes.yml` contre les mêmes adversaires, avec et sans : l'écart au journal, avec son intervalle
