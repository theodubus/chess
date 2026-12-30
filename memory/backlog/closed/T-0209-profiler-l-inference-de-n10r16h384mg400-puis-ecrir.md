<!-- socle: couche=backlog zone=publique -->
# T-0209 — Profiler l'inférence de n10r16h384mg400, puis écrire et mesurer au rejeu ses leviers de temps, un par un, à arbre identique

> statut : fait · origine : J-2026-12-30-K · besoin : B-0175 · lu : backlog@a4902d2f · ref : J-2026-12-30-X

Le profil d'abord, sur le vrai réseau et non sur des lignes nulles ; puis un levier à la fois, au skill `mesurer-l-inference` : même arbre, code machine lu, rejeu entrelacé avec son témoin, runners avant d'entrer. Tout SIMD suit ADR-0039.

## Fait quand

- [x] le profil de l'inférence à menaces au journal, étage par étage (J-2026-12-30-N)
- [x] chaque levier essayé a son attendu écrit avant et son chiffre au rejeu (J-2026-12-30-N)
- [x] ceux qui rendent du temps sont dans `main`, confrontés en test à la version scalaire et confirmés sur les runners : la table par couple, × 0,980 (J-2026-12-30-X)
