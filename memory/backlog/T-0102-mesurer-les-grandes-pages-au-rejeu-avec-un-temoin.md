<!-- socle: couche=backlog zone=publique -->
# T-0102 — Mesurer les grandes pages au rejeu, avec un témoin, table et réseau séparés, puis les demander si le gain est démontré

> statut : ouvert · origine : J-2026-12-22-V · besoin : B-0147 · lu : backlog@ad7931e2

Le livrable : le temps de chaque variante au rejeu entrelacé, puis, si le
gain est démontré, le moteur qui demande lui-même ses grandes pages.

- **Un seul binaire à interrupteur** (`SR_THP`), pour que rien d'autre ne
  change que les pages : la table seule, le réseau seul, les deux, et le
  réglage de la glibc comme point de comparaison.
- **Le moyen** : `madvise(MADV_HUGEPAGE)` sur la réserve d'un vecteur,
  avant son premier accès, comme Stockfish pour sa table et son réseau
  (`src/memory.cpp` et `src/shm_unix.h`, `358d194`). C'est un bloc
  `unsafe` hors de l'inférence : il demande sa décision (ADR-0050).
- **Ce que la mesure ne dit pas seule** : le réglage du noyau des
  runners, et ce que valent ces pages sous Windows et sur Mac, où rien
  ne doit changer.
- `engine/` ne change sur `main` qu'une fois le match du `θ` de T-0098
  lancé.
- **L'entrée sur `main` attend aussi la réponse à D-0101** : réunir les
  historiques récrit, dans les assertions de six tests, le nom de trois
  champs, aucune valeur ne changeant. Le commit attend la réponse.

## Fait quand

- [x] le temps des variantes au rejeu, contre une base au même binaire et avec un témoin, la règle écrite avant (J-2026-12-22-V) : la table × 0,967, le réseau seul rien de démontré (J-2026-12-22-X)
- [ ] si le gain est démontré : le code, son test, sa décision, et le temps du candidat contre `main` ; sinon B-0147 clos sur la mesure
- [ ] le réglage du noyau d'un runner relevé, et le temps mesuré dessus
