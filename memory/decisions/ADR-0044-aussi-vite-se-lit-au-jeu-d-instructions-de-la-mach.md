<!-- socle: couche=decisions zone=publique -->
# ADR-0044 — « Aussi vite » se lit au jeu d'instructions de la machine de la CCRL, un Haswell

> statut : acceptée · date : 2026-12-03 · ref : B-0095@b5dbcab9, T-0035@46306afe, J-2026-12-03-S@1b2449e3, ADR-0031@68603ba7, F-0017@eeebd0ee · lu : decisions@780ee3f3

## Contexte

B-0095 veut chaque adversaire de `classes.yml` aussi vite que son
binaire officiel. Le relevé de J-2026-12-03-S ne se lit pas sans dire
« aussi vite » sur quelle machine :

- **la machine de la CCRL 40/15 est un i7-4770k**, un Haswell
  (`memory/archives/ccrl-4015-open-source-1cpu-2026-11-27.txt`) : AVX2,
  BMI2, FMA, ni AVX-512 ni VNNI — le jeu `x86-64-v3`. La cadence du banc
  se recale sur le runner au banc de Stockfish 10, construit
  `x86-64-bmi2` : un moteur qui tient le même jeu d'instructions gagne,
  du 4770k au runner, à peu près ce que gagne l'étalon ;
- **le binaire `universal` de Stockfish 19 choisit sa tranche à
  l'exécution** (`src/universal/entry_x86.cpp` au tag `sf_19`) :
  `avx512icl` sur l'EPYC 9V45 du relevé, `bmi2` sur un Haswell
  (`scripts/check_universal.sh`, `hsw:x86-64-bmi2`). Le rapport 0,81 de
  notre construction `x86-64-bmi2` le compare à de l'AVX-512 que la CCRL
  n'avait pas ;
- **cinq de nos recettes visent `native`** (Demolito, Simbelmyne, Cadie,
  Willow, akimbo) : sur un runner à AVX-512 — trois modèles sur quatre
  au relevé —, l'adversaire en reçoit, joue au-dessus de sa note, et
  d'autant plus que le runner est récent (F-0017).

## Décision

1. **Le banc reproduit le jeu d'instructions de la machine de la CCRL,
   dans les deux sens.** Un adversaire n'emploie pas moins que ce que la
   CCRL lui a fait tourner — il jouerait sous sa note et gonflerait notre
   estimation —, ni plus — AVX-512, VNNI : il jouerait au-dessus, et la
   dégonflerait selon le runner. Notre moteur y est déjà (`x86-64-v3`,
   ADR-0031), l'étalon de la cadence aussi.
2. **Une recette qui vise `native` vise `haswell`**
   (`-march=haswell`, `-C target-cpu=haswell`), le reste de la recette de
   l'auteur inchangé ; une recette déjà bornée sous Haswell reste telle
   quelle.
3. **« Aussi vite » : pas plus lent, au-delà de la dispersion du
   témoin, que le binaire officiel que la machine de la CCRL aurait fait
   tourner** — celui que son auteur destine à ce jeu d'instructions
   (`x86-64-v3`, `avx2`, `bmi2`) ; un binaire qui choisit à l'exécution
   se mesure sur sa tranche de Haswell, jamais sur l'AVX-512.
4. **Un adversaire plus lent joue son binaire officiel**, épinglé par son
   empreinte, plutôt qu'une reconstruction aux options devinées : c'est
   ce binaire-là que la CCRL a noté. Un adversaire plus rapide se tolère
   et se dit au relevé : il joue un peu au-dessus de sa note, et
   l'estimation en est prudente.

## Conséquences

- `classes.yml` change de recette pour Demolito, Simbelmyne et Willow
  (`haswell`), et fait jouer leur binaire officiel à Cadie et akimbo,
  plus lents que lui au relevé (T-0035, T-0036@86d217af) ; un run
  `vitesse` de chacun le constate.
- Une série d'avant ne se compare pas à une série d'après sans le dire,
  comme pour le livre (D-0053@f52186e7). L'étalonnage Mr Bob contre
  Demolito (T-0031@eba712a5) s'est joué avant, Demolito construit
  `native` ; Mr Bob ne change pas. **Ce que pèse le changement de la
  recette de Demolito n'est pas mesuré** : il ne publie aucun binaire
  pour Linux, et un run `vitesse` ne l'oppose qu'à lui-même ; seule une
  comparaison des deux constructions sur un même runner le dirait.
- La tranche de Haswell d'un binaire universel se mesure sur un runner
  sans AVX-512 ni AVX-VNNI (l'EPYC 7763, où Stockfish 19 la choisit de
  lui-même), ou ailleurs sous un masque de CPUID
  (`arch_prctl(ARCH_SET_CPUID)`, que permettent les Xeon 6975P-C et non
  les EPYC 9V74, J-2026-12-03-W@1a07e20c) ; la commande `compiler` de Stockfish
  dit la tranche jouée, et le relevé dit la machine.
- Se défaire : remettre `native` dans les recettes et lire les rapports
  contre le meilleur binaire du runner ; rien d'autre n'en dépend.
