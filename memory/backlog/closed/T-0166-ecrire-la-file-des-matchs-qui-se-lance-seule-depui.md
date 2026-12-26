<!-- socle: couche=backlog zone=publique -->
# T-0166 — Écrire la file des matchs qui se lance seule depuis GitHub : un workflow planifié, le second regard d'ADR-0054, l'arrêt sur anomalie

> statut : fait · origine : D-0117 · besoin : B-0160 · lu : backlog@24efe44a · ref : J-2026-12-26-AO

Un workflow planifié, tout chez GitHub : la file, versionnée dans `main`, une ligne par match ; à chaque réveil, il compte les jobs en cours,
balayage de mutation compris, et lance les suivants, seize au plus (D-0004). La logique est celle de `file.py`
(`tools/attic/t0134-sonde-reductions.patch`), en script éprouvé hors du YAML. Lancer un workflow avec le jeton du dépôt marche déjà ici :
`spsa.yml` relance ainsi ses manches.

**Ce qu'il fait seul** : le second regard d'ADR-0054, calculé par `tools/mettre-en-commun.sh --regard`, douze jobs de plus en tête de file ; le
retrait d'un match dont un job échoue ou rend une anomalie, signalé par une issue. **Ce qu'il ne fait jamais** : fusionner, rendre un verdict.
Une ligne de la file le met en pause. Les matchs groupés d'une même base restent groupés (T-0167).

**À prévoir** : un réveil planifié peut glisser ou sauter ; deux réveils ne doivent pas lancer deux fois le même job ; la durée de garde des
journaux de match, que `relever.py` lit, se vérifie, et ce qu'un verdict demande se garde dans l'artefact sinon.

## Fait quand

- [x] le script éprouvé sur des cas fabriqués : la limite de seize, aucun doublon, le second regard, l'arrêt sur anomalie, la pause
- [x] un modèle de menace écrit, le workflow lançant des jobs sans surveillance (B-0160)
- [x] un match lancé par la file la réveille en finissant (J-2026-12-25-AS, prouvé en J-2026-12-25-BE)
- [x] vingt-quatre heures de matchs enchaînés sans session, relues au journal (J-2026-12-26-AO)
