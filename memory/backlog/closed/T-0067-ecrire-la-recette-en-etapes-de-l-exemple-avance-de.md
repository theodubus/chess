<!-- socle: couche=backlog zone=publique -->
# T-0067 — Écrire la recette en étapes de l'exemple avancé de bullet en options de tools/nnue-train

> statut : fait · origine : J-2026-12-15-M · besoin : B-0123 · lu : backlog@b72ce88b · ref : J-2026-12-15-N

Un commit dans `tools/nnue-train` : la recette de l'exemple avancé de
bullet (`examples/advanced/main.rs`, commit `10e7e82`), relue au source,
écrite en une option répétable `--etape SUPERLOTS:PAS_DEBUT:PAS_FIN:WDL_DEBUT:WDL_FIN`.
Dans chaque étape, le pas suit `lr::LinearDecayLR` et le poids du
résultat `wdl::LinearWDL`, compteurs de superlot repartant de 1, comme
`lr::Sequence` et `wdl::Sequence` les enchaînent ; la chauffe de
l'exemple est deux étapes (montée, puis descente). Les étapes
remplacent `--superlots`, `--pas`, `--pas-final`, `--wdl` et
`--wdl-final`, exclusifs d'elles ; le nombre de superlots est leur
somme. **Hors du levier** : le lot de 131 072 positions de l'exemple,
qui n'est pas une étape et qui chargerait les 4 Go de la carte de
Théo (F-0020) ; `--lot` reste à part.

## Fait quand

- [x] la recette de l'exemple relue au commit épinglé, ses trois appels de `train` et leurs ordonnanceurs, au journal
- [x] un test confronte le pas et le poids de chaque superlot de la recette à l'exemple, ses 1 100 superlots, aux formules de `LinearDecayLR` et `LinearWDL` du commit épinglé, dont la première étape d'une montée et le dernier superlot de chaque étape
- [x] les refus testés : une étape mal écrite, un pas hors de ]0 ; 10 × le pas par défaut], un poids hors de [0 ; 1], des étapes avec une option qu'elles remplacent
- [x] la ligne de recette imprimée dit chaque étape ; `tools/README.md` nomme l'option
- [x] `tools/nnue-train` compile `--locked` et passe ses tests contre le runtime factice
