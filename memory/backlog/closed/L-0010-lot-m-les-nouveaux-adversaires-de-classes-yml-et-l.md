<!-- socle: couche=backlog zone=publique -->
# L-0010 — Lot M : les nouveaux adversaires de classes.yml et l'étalonnage du banc (B-0088)

> statut : fait · origine : J-2026-11-30-T · après : T-0020 · lu : backlog@2d36067e · utilisation-début : 1 %, 11 % · ref : J-2026-11-30-U · utilisation-fin : 30 %, 15 %

Une seule tâche de B-0088 (JA-0002), T-0020 : les nouveaux adversaires de
`.github/workflows/classes.yml`, Stockfish 19 non bridé, le mode
d'étalonnage, seize parties par défaut, et la sortie de Stockfish bridé de
la routine (D-0043) dans `tools/README.md` et les skills
`situer-le-moteur` et `embarquer-un-reseau` ; puis un essai de la chaîne
par adversaire et pour l'étalonnage, à cadence courte, **sans aucune
mesure** (D-0042). Son `après` ne nomme pas L-0009 : T-0017, sa dernière
tâche, attend la mise à jour du socle que Théo fait ensuite, et D-0042
fait passer ce lot avant elle.

## Revues

### Passe 1 — 2026-11-30

Commits : 05610c4..94b3ed1
- Bloquant : le binaire de Texel cherché sous build/app/texel au lieu de build/ (EXECUTABLE_OUTPUT_PATH), essai 46514947170 en échec
- Ouvre : rien
