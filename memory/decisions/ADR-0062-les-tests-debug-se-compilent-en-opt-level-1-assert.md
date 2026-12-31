<!-- socle: couche=decisions zone=publique -->
# ADR-0062 — Les tests debug se compilent en opt-level 1 : assertions et contrôles de débordement gardés

> statut : acceptée · date : 2026-12-31 · ref : J-2026-12-31-E@d6bf44fd · lu : decisions@b136bc18

## Contexte

La suite debug tourne au hook de fin de tour, à chaque push et en CI. Au profil par défaut, `opt-level` 0, elle prend 399 à 404 s au conteneur et 390 s en CI, avant même le réseau à menaces ; le socle avertit au-delà de 300 s. Presque tout ce temps va à l'inférence du réseau et à la recherche, que rien n'optimise.

Mesuré le 31 déc. sur le même arbre, quatre cœurs, `cargo test --workspace` :

| profil | compilation depuis zéro | tests | résultat |
|---|---|---|---|
| `opt-level` 0 | 25 à 35 s | ~400 s, compilation comprise | tout passe |
| `opt-level` 1 | 49 s | **15 s** | 533 passés, 18 ignorés, aucun échec |

## Décision

`[profile.dev]` passe à `opt-level = 1`, `debug-assertions` et `overflow-checks` écrits à vrai. Les mêmes tests tournent, aussi souvent, avec les mêmes contrôles : un coup illégal panique toujours, un débordement aussi.

**Écarté** : relever le seuil du socle, qui aurait gardé l'attente ; ne lancer qu'une partie des tests au push, qui aurait gardé moins.

## Conséquences

- Un débogueur montre moins de variables, et une petite retouche se recompile un peu plus lentement ; pour l'ancien profil le temps d'une commande, `CARGO_PROFILE_DEV_OPT_LEVEL=0`.
- Le moteur livré, le banc, les matchs et le balayage de mutation ne changent pas : ils ont leurs propres profils.
- Le défaire : retirer le bloc de `Cargo.toml`.
