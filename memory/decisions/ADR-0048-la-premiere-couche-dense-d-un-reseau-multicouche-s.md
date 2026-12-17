<!-- socle: couche=decisions zone=publique -->
# ADR-0048 — La première couche dense d'un réseau multicouche se stocke en i16 à × 512, et n10r16h512l se requantifie depuis raw.bin

> statut : acceptée · date : 2026-12-17 · ref : J-2026-12-17-K@bfaeb3c8, J-2026-12-17-J@8971acf1, T-0078@483c7c55, B-0021@9eac0e2e, T-0071@afc938aa, T-0068@0560e6d0, F-0007@86ee1042, ADR-0032@9ce9f689, ADR-0038@280dd26c · lu : decisions@aded834e

## Contexte

n10r16h512l, le premier réseau à couches denses 16 et 32 entraîné
jusqu'au bout (séance C5), a été refusé par la confrontation de
`tools/nnue-train` : écart médian 8, maximal 79 (admis 15 et 50). La
décomposition couche par couche (J-2026-12-17-K) innocente l'inférence
du moteur, qui rend le réseau quantifié à moins d'un centième, et
nomme la cause : la première couche dense, quantifiée en `i8` à × 64
comme dans `examples/progression/4_multi_layer.rs` de bullet. Son pas,
1/64, est du même ordre que le poids médian qu'il arrondit (0,023) ;
sur les 2 494 positions du corpus de rejeu, l'écart au flottant vaut
7,5 de médiane, 59 au p99, 98 au plus, et 2 % des positions dépassent
50. Le critère avait raison : cette erreur joue. Il ne se change pas.

## Décision

1. **La première couche dense se stocke en `i16` à `QL1` = 512**, au
   lieu de l'`i8` à × 64 de l'exemple : `tools/nnue-train` l'écrit par
   `round().quantise::<i16>(QL1)`, le moteur la lit en `i16`. Mesuré sur
   le corpus : 2,8 de médiane, 16,6 au p99, 44,7 au plus, aucune
   position au-delà de 50 — à deux ou trois centièmes du plancher que
   laisse l'accumulateur à × 255 (2,5, 14,7, 36,1, la première couche
   en flottants). **Écartés** : × 256, une position à 50,7 ; × 1 024,
   presque rien de plus (40,1 au plus) pour des tranches deux fois plus
   courtes ; la borne ±0,99 et l'`i8` à × 128 de l'exemple avancé, qui
   demanderaient de réentraîner (vingt heures de la carte de Théo) :
   posée après coup, la borne seule déplace l'évaluation jusqu'à 249
   centièmes ; garder × 64 et assouplir le critère, que l'erreur
   mesurée contredit.
2. **Le produit ne déborde pas, par construction** : le chargeur refuse
   un poids de la première couche au-delà de `2 × QL1` (2,0 en
   flottant ; bullet borne à ±1,98) ; une activation vaut au plus
   `QA²` = 65 025 ; la somme se fait en `i32` par tranches de 32
   termes, puis en `i64`, et une assertion à la compilation vérifie
   qu'une tranche tient (32 × 65 025 × 1 024 < 2³¹). Le résultat reste
   une somme d'entiers exacte, indépendante de l'ordre : le même arbre
   sur chaque binaire.
3. **n10r16h512l se requantifie depuis `raw.bin`, sans réentraîner** :
   l'accumulateur de son `quantised.bin`, au bit près, puis
   `round(512 × l1w)` des poids flottants de `raw.bin`, puis ses couches
   flottantes. C'est, octet pour octet, le fichier que `tools/nnue-train`
   aurait écrit au nouveau format pour les mêmes poids : sa
   confrontation se fait contre les valeurs de l'entraîneur de la table
   de Théo (J-2026-12-17-J), au même critère. Mesuré dans la sonde :
   médian 2, maximal 18.

## Conséquences

- Rien ne change au moteur qui joue : aucun réseau à couches n'est
  embarqué (`ARCH.layers` vaut `None`), ni le banc ni l'arbre. e125te,
  sans couches, n'est pas touché.
- La première couche pèse deux fois plus (16 Ko par seau de sortie au
  lieu de 8) : le temps du passage avant se mesure au rejeu avant tout
  match, avec le produit creux de T-0071, que B-0021 exige déjà.
- Un réseau à couches écrit à l'ancien format a une autre taille de
  fichier, et le chargeur le refuse : aucun ne se lit de travers.
- Le défaire : `QL1` et le type de la couche reviennent à `i8` × 64,
  dans le moteur et dans `tools/nnue-train`, et un réseau se
  requantifie de même depuis son `raw.bin`. L'erreur de l'accumulateur,
  au plus 36 centièmes sur le corpus, reste à × 255 : la réduire serait
  une autre décision.
