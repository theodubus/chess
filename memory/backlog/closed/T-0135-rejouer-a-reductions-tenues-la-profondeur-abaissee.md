<!-- socle: couche=backlog zone=publique -->
# T-0135 — Rejouer à réductions tenues la profondeur abaissée de deux plis après un relèvement d'alpha, puis la mesurer si elle passe

> statut : fait · origine : J-2026-12-23-AV · besoin : B-0111 · lu : backlog@cec533ff · ref : J-2026-12-27-C

`amoins`, la dernière forme de la LMR que le premier écran commun a passée sans match
(J-2026-12-22-AK) : la profondeur des coups suivants abaissée dès qu'un coup relève `alpha`, à
**deux plis** et non trois (J-2026-12-22-BK). À trois plis, son arbre est à × 0,708 : celui
d'une coupe de plus, et quatre coupes de suite n'ont rien rendu.

**Au rejeu, à réductions tenues** (skill `passer-a-l-ecran`) : la note de la LMR décalée pour
que la réduction moyenne, ces plis compris, soit celle du témoin à 0,02 pli près. La règle de
J-2026-12-23-T la juge : au-dessus de × 1,01, fermée sans match. Son code, à trois plis, est
dans `tools/attic/t0105-sonde-ecran-commun.patch`. **Derrière** les candidats de L-0069, de
L-0070 et de L-0071 dans la file.

**D-0108 est validée** (24 déc.) : le candidat change la profondeur de recherche de cinq tests, dans son
commit, et la garde s'il gagne.

## Fait quand

- [x] son arbre à réductions tenues, au journal, contre un attendu écrit avant (J-2026-12-23-BB)
- [x] son verdict à `8+0,08` si elle passe, ou sa fermeture par la règle (+3,23 ± 2,54, J-2026-12-27-C ; elle entre par le groupe de T-0189)
