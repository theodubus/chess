<!-- socle: couche=backlog zone=publique -->
# B-0140 — Accélérer le passage avant d'un réseau à couches : la première couche creuse à ~33 % du temps d'un nœud de n10r16h512l, les flottantes à ~11 %

> statut : fait · origine : J-2026-12-18-J · lu : backlog@fe05cb74 · ref : J-2026-12-19-I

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

**Le verdict l'a sorti de la réserve** (J-2026-12-18-Y) : n10r16h512l
perd à temps égal, −65,92 ± 4,73, et gagne à temps compensé, +18,68 ±
3,33 ; la règle de T-0081 et D-0086 fait continuer l'axe par ce
besoin, puis refaire le match à temps égal (B-0021). **Ce qu'il y
faut**, une conversion par ces deux mesures : le réseau à couches ne
passe zéro à temps égal qu'à un rapport des n/s de ~0,82 à 0,88 du
réseau qui joue, contre 0,484 — chaque nœud ~1,8 fois moins cher.
Les deux leviers ci-dessus, même gratuits à leur part mesurée, n'y
mènent qu'à ~0,87 : leur marge, +5 à +20, ne suffit pas seule à
retourner le match. Chaque levier entré se juge donc aussi au rapport
qu'il rend, remesuré au rejeu (`--nps`), et le match à temps égal ne se
refait qu'avec l'attendu que ce rapport donne, écrit avant.

## Satisfait quand

- [x] chaque levier mesuré au rejeu contre le code du jour, son temps au journal, et entré seulement s'il rend du temps — la première couche creuse (T-0086), les deux flottantes (T-0087 : A au bit près, B à × 1,011, J-2026-12-19-I) ; n10r16h512l à ≈ × 0,559 du réseau qui joue
- [x] la sortie d'un ordre flottant neuf confrontée en test à une référence en `f64`, et la même empreinte sur les quatre systèmes (`tools/binaires.sh`) — bornée : le test (J-2026-12-19-G) ; la même empreinte en CI, qui ne passe pas par les couches denses, et en local `x86-64` contre `x86-64-v3` au réseau à couches (J-2026-12-19-I) ; le reste à B-0141
