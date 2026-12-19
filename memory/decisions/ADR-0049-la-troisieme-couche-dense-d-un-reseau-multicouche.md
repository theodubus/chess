<!-- socle: couche=decisions zone=publique -->
# ADR-0049 — La troisième couche dense d'un réseau multicouche se somme sur huit voies réduites par moitiés, un ordre fixe qui se vectorise

> statut : acceptée · date : 2026-12-19 · ref : J-2026-12-19-I@a8a098c7, J-2026-12-19-G@32e33ece, J-2026-12-19-E@5545280e, J-2026-12-19-H@3c49560c, J-2026-12-19-D@0a5deef4, J-2026-11-17-W@a4e6e5fc, T-0087@759e3dec, B-0140@68d8275e, B-0141@5eb5ec25, ADR-0048@4cc50181, ADR-0031@68603ba7, F-0021@f77b14b7, F-0015@53b952b5, B-0021@081d51ec, T-0081@2d1d06b6, L-0051@95f8c8c1 · lu : decisions@5e0b2bd3

## Contexte

Les deux couches flottantes d'un réseau multicouche (`Arch::layers`) se
calculent en `f32` « dans un ordre fixe — jamais de `mul_add` ni de
somme réordonnée, sans quoi deux binaires ne chercheraient plus le même
arbre ». La règle vient d'`AGENTS.md`, depuis le 2 nov. 2026, archivée
en J-2026-11-17-W ; T-0087 et J-2026-12-19-E l'attribuaient à tort à
ADR-0048, qui n'en dit rien (la revue de L-0051, J-2026-12-19-H).

Dans la troisième couche, la sortie, cet ordre était la somme
séquentielle : le biais, puis les 32 termes l'un après l'autre. C'est
une chaîne de 32 additions dépendantes, que le compilateur ne peut pas
vectoriser sans changer l'arrondi. Le temps A de T-0087 a vectorisé la
deuxième couche au bit près, en changeant seulement le sens du
parcours (J-2026-12-19-D). La troisième ne le permet pas : la vectoriser
demande un autre ordre, donc un autre arrondi, et un autre arbre pour un
réseau à couches. Aucun réseau à couches ne joue sur `main`.

## Décision

1. **La sortie se somme sur huit voies** (`Dense::output`,
   `engine/src/nnue.rs`). La voie `v` reçoit dans l'ordre les termes
   `v`, `v + 8`, `v + 16`…, en partant de zéro. Les voies se réduisent
   ensuite par moitiés : la voie `i` reçoit la voie `i + 4`, puis la
   voie `i` reçoit la voie `i + 2`, puis 0 reçoit 1. Le biais s'ajoute en
   dernier. Tout se fait en `f32`, sans `mul_add`, et les réductions
   s'écrivent une à une. Les poids de chaque seau sont complétés de
   zéros au chargement, jusqu'au multiple de huit. **Cet ordre est fixe
   et écrit dans le code** : tous les binaires rendent la même sortie,
   comme le demande ADR-0031.
2. **La règle devient « un ordre fixe, écrit dans le code »**, au lieu
   de « jamais de somme réordonnée ». Elle se lit ainsi :
   - la deuxième couche garde l'ordre séquentiel de chaque sortie, par
     groupes de huit sorties ;
   - la troisième suit l'ordre ci-dessus ;
   - aucune ne prend de `mul_add`, ni d'ordre que le compilateur
     choisirait.
   Changer l'un de ces ordres, ou `LANES`, change l'arbre d'un réseau à
   couches. Un tel changement se décide donc comme celui-ci : un test
   contre une référence en `f64`, et une mesure au rejeu.
3. **Le garde, en test** :
   `la_sortie_sur_huit_voies_suit_son_ordre_et_tient_sa_borne_contre_la_somme_exacte`
   vérifie deux choses :
   - l'ordre au bit près, contre sa définition terme à terme ;
   - l'écart à la somme exacte en `f64`, sous la borne écrite avant :
     2⁻²⁰ × (|biais| + Σ |xᵢ wᵢ|).

   Le pire écart mesuré vaut 0,10 de la borne, et 59 % des sorties
   changent de bits contre la somme séquentielle (J-2026-12-19-G).

## Conséquences

- **Mesuré au rejeu `--nps`** (J-2026-12-19-I) : × 1,011 de nœuds par
  seconde pour n10r16h512l, IC × 1,003 à × 1,017, sur cent vingt tours.
  La règle écrite avant voulait l'IC entier au-dessus de × 1, et il
  l'est. Converti par F-0015, cela fait +0,4 à +2,6 Elo, pour un réseau à
  couches seulement.
- **Le moteur qui joue ne change pas** : N10r16h512 n'a pas de couches,
  et le banc et l'arbre sont les mêmes (`tools/binaires.sh --comparer`).
- **n10r16h512l cherche un autre arbre** qu'au verdict de T-0081
  (+0,03 % de nœuds sur le corpus). Le match à temps égal de B-0021 se
  refera sur ce code.
- **Les quatre systèmes** : en local, `x86-64` et `x86-64-v3` cherchent
  le même arbre, n10r16h512l embarqué, sur les 2 494 positions du corpus
  (J-2026-12-19-I). La CI ne le vérifie pas encore : son empreinte ne
  passe pas par les couches denses, et ne verrait pas un écart de cette
  taille même avec un réseau à couches embarqué (B-0141, à faire avant
  qu'un tel réseau ne joue).
- **Le défaire** : revenir à la somme séquentielle, depuis le biais,
  dans `Dense::output`, et retirer la complétion des poids. Cela rend
  l'arbre d'avant (`03c357e`) et coûte le pour cent mesuré.
