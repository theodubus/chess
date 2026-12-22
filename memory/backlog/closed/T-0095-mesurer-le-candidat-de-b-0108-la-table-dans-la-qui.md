<!-- socle: couche=backlog zone=publique -->
# T-0095 — Mesurer le candidat de B-0108, la table dans la quiescence, par son match à 8+0,08 au critère écrit avant

> statut : fait · origine : J-2026-12-21-AB · besoin : B-0108 · lu : backlog@d9cd2a2c · ref : J-2026-12-22-B

Le candidat de l'écran (`tools/attic/b0108-table-quiescence.patch`),
commité puis révoqué aussitôt, le nombre de nœuds du banc recopié dans
`larbre_de_recherche_ne_bouge_pas_en_silence` si D-0095 l'autorise (33 018), la
référence de la profondeur 7 corrigée dans `AGENTS.md` et `README.md` (72 896),
la colonne de l'attic à « non » pour les six rustines de la quiescence
qui cessent de s'appliquer (J-2026-12-21-AC), que la révocation remet,
`tools/verify.sh` vert, relu sans contexte (plus de 150 lignes), puis son
match de quatre jobs à `8+0,08` contre son parent, l'attendu, le critère
et la puissance de J-2026-12-21-AB ; le verdict par le skill
`rendre-un-verdict`, et s'il gagne, la révocation révoquée et le plafond
de mutation relu. D-0095 validée par Théo (J-2026-12-21-AD).

## Fait quand

- [x] le candidat commité, révoqué, et rejoué à la profondeur 10 au nœud près de sa variante d'écran (`e9f8f4b`, `c05e15c`, J-2026-12-21-AH)
- [x] le verdict de son match au journal, au critère de J-2026-12-21-AB, et le candidat fusionné ou laissé à l'attic selon lui (J-2026-12-22-B : gagnant sans le pat, +7,38 ± 2,92 ; ni fusionné ni laissé, il se remesure d'abord sur le pat, entré seul avant lui — T-0097, comme J-2026-12-21-AH le prévoyait)
