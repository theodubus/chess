<!-- socle: couche=backlog zone=publique -->
# T-0154 — Relire à la profondeur 16 ProbCut, le multi-cut, le razoring et les trois formes de B-0109, avant les neuf de T-0148

> statut : fait · origine : D-0114 · besoin : B-0153 · lu : backlog@a97fc6c3 · ref : J-2026-12-25-AM

Troisième suggestion de la quatrième revue de cap, retenue par Théo. ProbCut s'est fermé « à rouvrir à une cadence où le moteur cherche à
16 plis et plus » (J-2026-11-18-BL) ; il en atteint 17 à `8+0,08` (F-0016). Son épargne doublait tous les deux plis, −0,24, −1,39 puis
−2,92 % aux profondeurs 10, 12 et 14.

Un écran de conteneur à la profondeur 16, sur la base du jour (skill `passer-a-l-ecran`) : ProbCut d'abord, puis le multi-cut et le
razoring (B-0029), puis `fuite`, `echec` et `pap`, fermées à la 12 par leur seul arbre (B-0109, J-2026-12-22-AK). Il passe **avant les neuf
de T-0148**. **Attendu** : −4 à −7 % d'arbre pour ProbCut, soit +10 Elo au plus, confiance faible.

L'arbre ne suffit pas à fermer une forme : sur treize formes mesurées, sa corrélation de rang avec l'Elo est de +0,26 à la 12 et +0,28 à la
16 (J-2026-12-24-AZ). La règle de fermeture s'écrit donc avant, avec T-0136.

**L'écran est lu** (J-2026-12-25-AD) : ProbCut passe la règle, `pc:180` × 0,951, et B-0029 comme B-0109 le disent. Son candidat est à l'attic,
`t0154-probcut.patch`, avec ses tests ; son match est écrit (J-2026-12-25-AH).

**Reste, dans l'ordre** : le faire relire, plus de 150 lignes ; le commiter puis le révoquer d'un seul push, avec les nombres du banc (30 201 nœuds
à la profondeur 6 dans `engine/tests/bench_reference.rs`, 60 917 à la 7 dans `AGENTS.md` et `README.md`) et les trois lignes de l'attic que sa
ligne nomme ; puis son `[[match]]` dans `tools/file-des-matchs.toml`, derrière T-0162.

## Fait quand

- [x] l'arbre à la 16 des six formes au journal, contre l'attendu et la règle écrits avant (J-2026-12-25-AB, J-2026-12-25-AD)
- [x] ProbCut a son match écrit s'il passe la règle, et B-0029 et B-0109 disent ce que l'écran a changé
