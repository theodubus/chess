<!-- socle: couche=backlog zone=publique -->
# B-0022 — Entraîner un réseau plus large que 512 unités

> statut : ouvert · origine : D-0004 · priorité : basse · lu : backlog@28b946bb

Troisième axe d'architecture. De 384 à 512 unités, le gain n'était plus
que d'environ +8 Elo, et chaque pas de largeur double à peu près la durée
d'entraînement. Théo, le 12 nov. 2026 : des réseaux plus larges, des
entraînements plus longs ou la location d'un serveur sont possibles si le
gain est réel, sans priorité s'il est marginal (D-0004).

Le seuil entre « réel » et « marginal », proposé par l'agent et validé par
Théo le 12 nov. 2026 (D-0007) : réel si le gain mesuré au pas précédent,
au point, atteint +10 Elo ; marginal en dessous. De 384 à 512 unités, il
était d'environ +8 : sous le seuil.

**Son coût, mesuré le 24 déc. avant tout entraînement** (J-2026-12-24-AV) : au même arbre, 768 unités prennent × 1,127 du temps de 512,
soit 16 à 21 Elo à rendre à nœuds égaux ; 640, × 1,057 ; 1 024, × 1,282. Attendu à temps égal, confiance faible : −5 à +8 pour 768,
toujours sous le seuil. Se rouvre par un levier d'inférence. Le
volume ne l'a pas rouvert : +1,7 ± 3,9 pour × 1,43 de données (J-2026-12-24-AX). À relire au verdict de B-0028, un réseau plus large
demandant plus de passes.

## Satisfait quand

- [x] Théo a dit le seuil qui sépare un gain réel d'un gain marginal
- [ ] un réseau à 768 unités est entraîné et mesuré contre le réseau embarqué, ou l'axe est fermé par le seuil, et le journal le dit
