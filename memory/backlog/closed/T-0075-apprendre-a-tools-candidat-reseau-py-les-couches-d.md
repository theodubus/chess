<!-- socle: couche=backlog zone=publique -->
# T-0075 — Apprendre à tools/candidat-reseau.py les couches denses d'ARCH, pour le candidat de n10r16h512l

> statut : fait · origine : J-2026-12-15-AD · besoin : B-0021 · après : T-0070 · lu : backlog@1f60689a · ref : ce commit

Vu en écrivant la suite de la séance C5 (J-2026-12-15-AD) :
`tools/candidat-reseau.py` ne sait écrire que `largeur=N` et `seaux=N`
(B-0072). Le candidat de n10r16h512l demande aussi la ligne `layers`
d'`ARCH`, `Some(Layers { l1: 16, l2: 32 })`. Sans elle, le candidat se
ferait à la main, ce que le script existe pour éviter. Le livrable : une
option `couches=L1xL2` (et `couches=aucune`), sur le modèle des deux
autres, qui change exactement une ligne, ou aucune si la valeur est déjà
en place, et refuse ce qu'elle ne sait pas écrire avant toute écriture.
La tâche ne sert qu'après la séance (T-0070), si n10r16h512l passe sa
confrontation.

## Fait quand

- [x] `engine/tests/candidat_reseau.rs` couvre `couches=16x32` sur un `nnue.rs` sans couches (une ligne changée), la même valeur déjà en place (aucune), et des refus sans écriture : une valeur mal écrite, des couches au-delà de `MAX_L1` ou `MAX_L2`, l'option donnée deux fois
- [x] `confrontation=test` (J-2026-12-18-I) : la table d'un réseau requantifié sans réentraîner (ADR-0048) lue dans le test de `nnue.rs` qui le charge, ses positions et son entraîneur confrontés à la sortie ; le test couvre son refus sans elle, son acceptation sur n10r16h512l, et le refus d'un entraîneur qui ne retombe pas sur la sortie
- [x] le docstring du script et `tools/README.md` nomment l'option
