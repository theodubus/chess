<!-- socle: couche=decisions zone=publique -->
# ADR-0058 — La première couche dense d'un réseau à couches joue à huit bits : le fichier garde l'i16, le moteur réduit chaque sortie à son plus grand poids, et l'entraîneur borne ces poids à ±0,99

> statut : acceptée · date : 2026-12-27 · ref : ADR-0048@4cc50181, ADR-0039@7e068c39, ADR-0049@48d8169c, ADR-0057@231f69da, T-0193@6a434eae, B-0165@8a8e2089, J-2026-12-17-K@bfaeb3c8, J-2026-12-26-AK@2600c392, J-2026-12-27-T@0e1cd33c · lu : decisions@4a0fc5f1

## Contexte

À huit bits, la première couche dense porte n10r16h512l de × 0,595 à × 0,88 de la vitesse du réseau qui joue (J-2026-12-26-AK), et il tient alors son temps à `8+0,08`, +2,03 ± 2,70 Elo contre son jumeau sans couches (J-2026-12-27-T) ; en `i16` il
en perdait 66. ADR-0048 a écarté l'`i8` parce qu'il fallait réentraîner. Le prochain réseau à couches s'entraîne de toute façon : son format se choisit avant.

L'erreur vient de l'arrondi des poids, dont le pas suit le plus grand. Lu sur la première couche de n10r16h512l, l'écart efficace d'un poids à son arrondi, sorties vivantes seules :

| format | borne des poids | écart efficace |
|---|---|---|
| `i8` × 64, l'exemple de bullet | ±1,98 | 0,00455 |
| `i8`, une échelle par sortie | ±1,98 | 0,00270 |
| `i8` × 128, l'exemple avancé | ±0,99 | 0,00239 |
| **`i8`, une échelle par sortie** | **±0,99** | **0,00199** |

74 poids sur 65 536 dépassent ±0,99, dans 41 sorties sur 128.

## Décision

1. **Le fichier ne change pas** : la première couche reste en `i16` à × 512 (ADR-0048, points 1 et 2), que le chargeur vérifie comme avant.
2. **Le moteur la réduit à huit bits au chargement** (`Network::in_bytes`, que `Network::from_bytes` appelle) : chaque sortie de chaque seau prend l'échelle où son plus grand poids vaut 127. L'échelle est gratuite, la somme en recevant une de toute façon pour devenir un flottant.
   Les activations vont de 0 à 254. Chaque paire de produits se borne à seize bits, en AVX2 comme dans la définition en Rust ordinaire : le même arbre partout.
3. **L'entraîneur borne ces poids à ±0,99** (`BYTE_RANGE`, `weight_limits`) pendant l'entraînement. Posée après coup, la même borne déplaçait l'évaluation jusqu'à 249 centièmes.
4. **Avec ou sans menaces**, à toute largeur multiple de 64, pour une première couche de seize sorties ; une autre garde le produit en `i16`, qui reste aussi la référence des tests.
5. Le SIMD reste dans le module d'ADR-0039, à ses conditions ; la fin flottante suit l'ordre d'ADR-0049 au bit près.

**Écartés** : écrire l'`i8` et ses échelles dans le fichier — un second format à lire, pour un double arrondi de moins qui ajoute environ 3 % à l'écart ; × 128 fixe, plus grossier dès qu'une sortie n'atteint pas la borne ; simuler l'arrondi pendant l'entraînement
(`faux_quantise` de bullet), qui fige une échelle unique et que rien ici n'a mesuré ; une borne plus basse, ±0,5 toucherait 585 poids et 74 sorties, à mesurer si l'arrondi gêne encore.

## Conséquences

- **Ce qui le garde** : l'AVX2 confronté à la définition, au bit près, avec et sans menaces ; et, dans `tools/nnue-train`, le moteur à huit bits confronté au graphe de l'entraîneur calculé sur le processeur, médian 0,8 et maximal 5,4 centièmes sur un réseau tiré au sort.
- **La confrontation de fin d'entraînement juge ce qui joue** : elle lit le réseau par `from_bytes`, donc à huit bits, au critère inchangé de 15 et 50.
- Le réseau qui joue n'a pas de couches : ni son arbre ni son temps ne changent (J-2026-12-27-Y@23c86d3d).
- Caler les arrondis ensemble après l'entraînement et ranger les neurones reste possible sans toucher au moteur : `caler.py`, dans `tools/attic/t0182-huit-bits.patch`, écrit un fichier de ce format.
- Changer la réduction, l'échelle ou la borne des paires change l'arbre d'un réseau à couches.
- Le défaire : retirer `in_bytes` et `ByteLayer`. Le fichier d'un réseau reste lisible en `i16`.
