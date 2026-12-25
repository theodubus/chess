<!-- socle: couche=backlog zone=publique -->
# B-0158 — Rejouer à 60+0,6 les deux changements de recherche entrés depuis le 23 déc., dont le contrôle ne retrouve pas le gain

> statut : fait · origine : J-2026-12-25-N · lu : backlog@ab7b16e2 · ref : J-2026-12-25-AL

Le contrôle à `60+0,6` du moteur du jour rend +1,58 ± 7,83 Elo contre `73e0398`, pour +18,3 de verdicts à `8+0,08` : 3,6 fois l'erreur
composée. Deux changements de recherche et un réseau sont entrés entre les deux. La cible est la force générale (ADR-0029) : un gain de
blitz qui coûte à cadence longue n'a pas sa place dans `main`.

## Satisfait quand

- [x] le groupe de T-0147 et les captures perdantes de T-0111 ont chacun leur verdict à `60+0,6`, l'attendu et le critère écrits avant (T-0161)
- [x] celui qui y perd est retiré ou limité, sa mesure aux deux cadences à l'appui, ou le journal dit qu'aucun n'y perd (J-2026-12-25-AL)
