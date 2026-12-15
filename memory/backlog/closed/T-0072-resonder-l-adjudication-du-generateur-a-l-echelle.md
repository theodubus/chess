<!-- socle: couche=backlog zone=publique -->
# T-0072 — Resonder l'adjudication du générateur à l'échelle de N10r16h512, à 1 250 nœuds

> statut : fait · origine : J-2026-12-15-P · besoin : B-0024 · lu : backlog@e9316890 · ref : J-2026-12-15-R

La rustine `tools/attic/n7-sonde-adjudication.patch`, appliquée dans une
copie isolée de `main` et construite, rejoue les mêmes parties avec puis
sans l'adjudication de gain (`WIN_ADJ_SCORE`, 2 000 tenu huit
demi-coups), au réseau qui joue et à la faite main pour témoin, au
budget de la tranche, 1 250 nœuds, et non plus à 5 000. Le critère reste
celui du n° 7 : sous 2 % d'adjugées qui finissent autrement jouées au
bout, le seuil reste ; au-dessus, il se relève avant la tranche, et la
sonde se refait au seuil neuf.

## Fait quand

- [x] l'attendu et le critère au journal, poussés avant la sonde
- [x] la sonde relevée au journal, son verdict dans la ligne « adjudication du générateur » de F-0009
- [x] la rustine, si sa construction ou son budget demandent une correction, corrigée à l'attic, et sa ligne de `tools/attic/README.md` avec elle
