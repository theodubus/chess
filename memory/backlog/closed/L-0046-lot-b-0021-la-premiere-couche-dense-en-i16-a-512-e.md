<!-- socle: couche=backlog zone=publique -->
# L-0046 — Lot B-0021 : la première couche dense en i16 à × 512, et n10r16h512l requantifié et confronté (T-0078)

> statut : fait · origine : J-2026-12-17-K · après : T-0078 · lu : backlog@5cff18f6 · utilisation-début : 2 % @ 2026-12-18T01:50:00Z, 6 % @ 2026-12-20T20:00:00Z · ref : ce commit · utilisation-fin : 22 % @ 2026-12-18T01:50:00Z, 10 % @ 2026-12-20T20:00:00Z

La dernière case de T-0078 : le correctif qu'ADR-0048 décide. La
première couche dense d'un réseau multicouche passe en `i16` à
`QL1` = 512 — le chargeur, `Dense`, le produit dense et le produit creux
(sous `cfg(test)`), les tranches de 32 termes et leur assertion à la
compilation, la borne de `2 × QL1` refusée au chargement, `Arch::bytes`,
leurs tests et leurs aides, la doc de `nnue.rs` et la phrase d'`AGENTS.md`
sur les tranches —, et `tools/nnue-train` l'écrit en `quantise::<i16>`.
n10r16h512l se requantifie depuis `raw.bin` et `quantised.bin` de
`proto/c5-l16x32` par un script sans dépendance, documenté ; le réseau,
sa sortie et sa courbe entrent dans `reseaux/`, et un test le confronte
aux valeurs de l'entraîneur de J-2026-12-17-J, au critère des autres
(médian 15, maximal 50) : il échoue sur le code d'avant, qui refuse la
taille du fichier. La taille attendue de `tools/seance-c5.sh` suit.

Fichiers : `engine/src/nnue.rs`, `tools/nnue-train/src/main.rs`,
`tools/seance-c5.sh`, un script de `tools/`, `tools/README.md`,
`AGENTS.md`, `reseaux/`, la mémoire. Plus de 150 lignes et un format que
deux parties lisent : revue adversariale. L-0045 (T-0071) se mesure
ensuite sur ce réseau.

## Revues

### Passe 1 — 2026-12-17

Commits : 9219a0a..3adc94c

- Ouvre : rien
