<!-- socle: couche=backlog zone=publique -->
# B-0140 — Accélérer le passage avant d'un réseau à couches : la première couche creuse à ~33 % du temps d'un nœud de n10r16h512l, les flottantes à ~11 %

> statut : ouvert · origine : J-2026-12-18-J · lu : backlog@fe05cb74 · réserve : n'a d'objet que si l'axe des couches survit à ses matchs (T-0081, T-0082) : sans réseau à couches qui joue ou se remesure, rien à accélérer ; à trier au verdict · trié : L-0048

Le rejeu de T-0077 (J-2026-12-18-J), sur n10r16h512l au code qui
jouera : doubler le passage avant creux coûte +45,4 % du temps d'un
nœud, la première couche creuse +33,4 %, les deux couches flottantes
+11,3 % — des coûts marginaux, donc des minorants. T-0077 s'est close
sans code, sa règle jugeant la part des flottantes dans le passage
(27 %, sous le tiers) ; c'est la part du temps d'un nœud qui dit ce
qu'une accélération rend. Converti par F-0015 (doubler le temps,
+107,7 ± 8,2 Elo à `8+0,08`), rendre 5 % du temps d'un nœud vaut ~+8
Elo, et le réseau à couches paie déjà environ deux fois le temps du
réseau qui joue (T-0081).

Deux leviers, chacun mesuré au rejeu (skill `mesurer-l-inference`) :
**la première couche creuse**, dont le code machine multiplie une
colonne de seize poids sur 128 bits quand deux `vpmulld ymm`
suffiraient (J-2026-12-16-P), à arbre identique ; **les flottantes**,
dans un ordre de sommation qui se vectorise, le même sur les quatre
systèmes (ADR-0031), sans `mul_add` — un autre arrondi, donc un autre
arbre pour un réseau à couches, à choisir avant qu'un tel réseau ne
joue. **Marge estimée** : +5 à +20 Elo pour les deux, confiance
faible — ce qu'on rend de chaque part n'est pas mesuré.

## Satisfait quand

- [ ] chaque levier mesuré au rejeu contre le code du jour, son temps au journal, et entré seulement s'il rend du temps
- [ ] la sortie d'un ordre flottant neuf confrontée en test à une référence en `f64`, et la même empreinte sur les quatre systèmes (`tools/binaires.sh`)
