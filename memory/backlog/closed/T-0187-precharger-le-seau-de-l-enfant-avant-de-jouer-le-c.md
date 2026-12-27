<!-- socle: couche=backlog zone=publique -->
# T-0187 — Précharger le seau de l'enfant avant de jouer le coup, et les tables de correction avant de les lire, à arbre identique, puis mesurer au rejeu

> statut : fait · origine : J-2026-12-26-BA · besoin : B-0162 · lu : backlog@d0f92fed · ref : J-2026-12-27-H

Deux leviers lus chez d'autres (J-2026-12-26-BA). Halogen calcule la clé de l'enfant AVANT de jouer le coup et précharge son seau pendant que le coup se joue (`e4091e8`, +2,1 % en AVX2) ; chez nous le
préchargement attend `play_unchecked`, dont il pourrait recouvrir le temps. Caissa précharge les tables de correction de l'enfant (`b02c47f`, +2,40 ± 1,60 à `5+0,05`).

La clé de l'enfant par différence est écrite pour `ETC_MIN_DEPTH`, dans `tools/attic/t0171-second-groupe-en-reglages.patch`. **Attendu**, confiance faible : × 0,98 à 1,00 du temps à eux deux.

**Mesuré au conteneur** (J-2026-12-26-BG) : `EARLY_PREFETCH` ne rend rien, fermé. `CORRECTION_FIRST` rend × 0,976, × 0,984 contre le témoin. **Ce qui reste** : l'écrire sans réglage, `self.correction(board, ply)` lue avant `known_eval`
dans `search_node` et dans `quiescence`, hors échec ; le commiter sur la branche, puis `rejeu.yml` contre son parent, trois ou quatre runs, chacun un processeur, quand la campagne SPSA rend ses places (vers 9 h 30 le 27 déc.). Il
entre dans `main` si le candidat bat le témoin sur les runners, et se révoque sinon.

## Fait quand

- [x] chaque levier à arbre identique, son temps au conteneur puis, sous × 0,995, par `rejeu.yml`, au journal (J-2026-12-26-BG, J-2026-12-27-H)
- [x] ce qui rend du temps dans `main` (ADR-0036), ou la raison qu'il n'y ait rien : la correction lue avant l'évaluation, × 0,992 (J-2026-12-27-H)
