<!-- socle: couche=backlog zone=publique -->
# T-0175 — Chercher le tranquille suivant huit clés à la fois au lieu de trier l'étage, puis le mesurer en match, les ex æquo changeant l'arbre

> statut : bloqué · attend : la réponse de Théo à D-0121 · origine : J-2026-12-25-BI · besoin : B-0162 · lu : backlog@ca10baa1

Le tri est le plus gros poste de l'ordre des coups : × 1,048 du temps s'il se double, dont les deux tiers aux étages de plus de vingt tranquilles
(J-2026-12-25-BI). Le tri de la bibliothèque y départage les ex æquo à sa façon : toute autre méthode change donc l'arbre, d'où un match.

**La forme** : une clé de 32 bits par tranquille, la note au-dessus des cases de départ et d'arrivée, donc jamais deux égales ; le coup suivant est la plus
grande clé sous la dernière rendue, cherchée huit à la fois par le compilateur, sans `unsafe`. L'étage ne se trie plus. La sonde :
`tools/attic/t0173-sonde-ordre-des-coups.patch`, `lev_vec` contre `ref_vec`, × 0,979 (0,974 à 0,982) au même arbre qu'elle.

**L'ordre** : après l'entrée de T-0173, dont elle part. **D'abord D-0121** : deux tests existants changent avec la forme, l'un parce que
ce qu'il affirme est faux sur `main`, l'autre parce qu'il compte l'ardoise en coups. Validée : la comparaison retirée dans un commit à part, puis la rustine
commitée et révoquée d'un seul push, et son `[[match]]` derrière T-0176.

## Fait quand

- [x] la forme écrite sans `unsafe`, chaque coup rendu une fois et dans l'ordre des notes, un test à l'appui
- [x] son temps contre le tri des mêmes clés, à arbre identique, au journal (J-2026-12-25-BP)
- [ ] le match à `8+0,08` en deux temps (ADR-0054), l'attendu et le critère écrits avant, et son verdict
