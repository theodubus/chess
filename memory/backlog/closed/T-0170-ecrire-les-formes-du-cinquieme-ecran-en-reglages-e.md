<!-- socle: couche=backlog zone=publique -->
# T-0170 — Écrire les formes du cinquième écran en réglages éteints, un seul commit de mesure, puis mettre leurs matchs dans la file

> statut : fait · origine : J-2026-12-25-AW · besoin : B-0160 · lu : backlog@aca36e82 · ref : J-2026-12-25-AZ

Les formes du cinquième écran que la règle de J-2026-12-25-AU envoie en match (T-0152), écrites en `reglage!` éteints par défaut : un seul commit
de mesure, `main` au nœud près, révoqué aussitôt, et chaque match le joue contre lui-même, le réglage posé au seul candidat, comme la nulle
oscillante (J-2026-12-25-AO) et comme un `θ` (ADR-0043). Un commit et une vérification au lieu d'un par forme ; aucune valeur attendue ne change.
Une forme qui gagne se récrit ensuite sans son réglage, avec ses tests, à l'arbre de ce binaire. Les verdicts restent à T-0152.

## Fait quand

- [x] chaque forme rend l'arbre de sa variante de la sonde au nœud et au coup près, et toutes éteintes, celui de `main`
- [x] l'attendu et le critère de chacune au journal avant son premier job, `tools/verify.sh` en entier vert, la revue faite
- [x] le commit et sa révocation poussés ensemble, les `[[match]]` en fin de file, dans `main`
