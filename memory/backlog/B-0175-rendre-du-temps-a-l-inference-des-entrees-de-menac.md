<!-- socle: couche=backlog zone=publique -->
# B-0175 — Rendre du temps à l'inférence des entrées de menaces, à arbre identique : × 1,44 du temps par nœud, et ~15 Elo par dixième rendu

> statut : ouvert · origine : J-2026-12-30-K · lu : backlog@a4902d2f

n10r16h384mg400 bat sa base de +11,63 ± 2,80 Elo en payant × 1,44 du temps par nœud (J-2026-12-30-D, J-2026-12-30-K). Rendre un dixième de ce temps vaut ~15 Elo à l'étalon (F-0015), entre sans match si l'arbre ne bouge pas (ADR-0036), et sert tout réseau à menaces à venir, le plus large d'abord.

**Ce qu'on sait** : la dérivation pesait × 1,14, les indices et leur préchargement + 0,12, les lignes de poids + 0,19, sur le prototype (J-2026-12-26-AN) ; la table par couple de pièces, × 0,977, mesurée × 0,980 sur les runners, est entrée (J-2026-12-30-X, ADR-0061) ; un seul accumulateur au lieu de deux rend ~2,5 % chez Reckless (J-2026-12-26-AD) ; la dérivation paresseuse épargnerait au plus un sixième du coût des menaces. Cinq autres leviers n'ont rien rendu (J-2026-12-30-N). **Restent sans chiffre** : un seul accumulateur, et le calcul des rayons de Reckless en AVX2.

## Satisfait quand

- [x] la part de chaque étage de l'inférence à menaces dans le temps d'un nœud, mesurée sur le vrai réseau, au journal (J-2026-12-30-N)
- [ ] chaque levier qui rend du temps, démontré au rejeu et confirmé par `rejeu.yml` sur les runners, est dans `main` ; les autres ont leur chiffre au journal
