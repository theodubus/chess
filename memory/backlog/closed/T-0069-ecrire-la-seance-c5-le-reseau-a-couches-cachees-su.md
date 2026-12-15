<!-- socle: couche=backlog zone=publique -->
# T-0069 — Écrire la séance C5 : le réseau à couches cachées sur les données de C4, puis la recette en étapes sur celles de e125t

> statut : fait · origine : J-2026-12-15-M · besoin : B-0021 · après : T-0067, T-0068 · lu : backlog@b72ce88b · ref : ce commit

Le script tools/seance-c5.sh, à écrire, sur le modèle de `tools/seance-c4.sh` et de
`tools/seance-b23.sh`, éprouvé au bac à sable (skill
`preparer-une-seance`) ; ses attendus et sa suite écrits avant.

1. **Le réseau à couches cachées, d'abord** : N10r16h512, le réseau qui
   joue, avec les couches denses 16 et 32 de `nnue::Layers` (l'exemple
   `4_multi_layer.rs` au commit épinglé, celui que le moteur relit) et
   rien d'autre — les données de C4 (`tools/c3-donnees.tsv`, leurs
   comptes retombant sur ceux de C4), sa recette (800 superlots, pas
   0,001, poids du résultat 0,5). La base est le réseau embarqué
   lui-même : aucune à refaire. Dans son arbre de travail, la seule
   ligne changée est `layers: None` d'`ARCH`.
2. **La recette en étapes, ensuite, et coupable** (B-0123) : e125t
   (`reseaux/e125t-768x16hm-512-s8-400.bin`) refait sur ses données
   (les 79 jobs à 1 250 nœuds de `tools/b23-jobs.tsv`, le job tenu à
   l'écart exclu) avec les étapes de T-0067, les proportions de
   l'exemple (100, 800 et 200 superlots) ramenées à 400 : 18 + 18 de
   chauffe, 291, 73. Il ne diffère de e125t que par la recette.

La taille de chaque fichier calculée à la main par `Arch::bytes` —
12 668 480 octets pour le réseau à couches, à confirmer —, la formule
relue dans `QuantTarget` de bullet au commit épinglé (`f32` sur quatre
octets, `i8` sur un) ; l'essai court la vérifie sur le fichier que
bullet écrit.

## Fait quand

- [x] le script passe le bac à sable : l'essai, la séance entière, une panne simulée et la relance, une relance qui ne refait rien, un téléchargement interrompu, `gh` déconnecté, un mode inconnu ; le faux entraîneur imprime la sortie du jour
- [x] `tools/nnue-train` compile `--locked` à l'architecture à couches, contre le runtime factice, dans l'arbre de travail du script
- [x] les attendus au journal, avant : la durée de chaque réseau par C4 et B-0023, la confrontation sous son critère, ce que les pertes pourront dire
- [x] la suite au journal, avant : la sonde des marges de chaque réseau, le produit creux et son temps au rejeu (T-0071) avant le match du réseau à couches, chaque match, son critère et sa puissance
- [x] `tools/README.md` nomme le script ; le mode d'emploi de Théo dans T-0070
