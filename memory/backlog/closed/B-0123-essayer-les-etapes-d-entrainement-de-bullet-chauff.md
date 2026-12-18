<!-- socle: couche=backlog zone=publique -->
# B-0123 — Essayer les étapes d'entraînement de bullet : chauffe du pas, entraînement par étapes

> statut : fait · origine : J-2026-12-14-M · lu : backlog@c3b82055 · ref : J-2026-12-18-C

Relevé de T-0063 (J-2026-12-14-J), ligne 44, renvoyée à JA-0004 sans y
être inscrite, reprise sur la question de Théo (J-2026-12-14-M).
L'exemple avancé de bullet (`examples/advanced/main.rs`, commit
`10e7e82`) entraîne avec une chauffe du pas et en plusieurs étapes. Notre
programme (`tools/nnue-train`) a déjà le poids du résultat qui varie
(`--wdl-final`) et le pas qui décroît (`--pas-final`), mais ni chauffe ni
étapes.

**Attendu** : inconnu, confiance faible ; une recette se mesure comme un
réseau. **Coût** : quelques lignes du programme, et une place dans une
séance sur la carte de Théo ; elle s'ajoute à la prochaine séance qui a
de la place, aux côtés de son réseau principal, jamais à sa place.

## Satisfait quand

- [x] la recette de l'exemple avancé, relue au commit épinglé, écrite en options du programme d'entraînement (T-0067)
- [x] un réseau entraîné avec elle, à données égales, contre le même sans elle : le verdict, au journal (J-2026-12-18-C)
