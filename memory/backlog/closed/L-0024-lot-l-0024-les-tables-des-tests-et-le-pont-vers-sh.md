<!-- socle: couche=backlog zone=publique -->
# L-0024 — Lot L-0024 : les tables des tests et le pont vers shakmaty-syzygy (T-0039)

> statut : fait · origine : J-2026-12-04-L · après : L-0023, T-0039 · lu : backlog@397639df · utilisation-début : 34 %, 14 % · ref : ce commit · utilisation-fin : 75 %, 19 %

Le premier pas de code de B-0058, une seule tâche : T-0039, la seule
prête qui ouvre la voie à T-0040, maintenant que D-0060 est validée.
Les dix tables à trois pièces sous `engine/tests/syzygy/`, le module qui
charge les tables, convertit un plateau de `cozy-chess`, sonde et
traduit le résultat en score, ses tests, la dépendance dans
`engine/Cargo.toml`, `Cargo.lock` et celui de `ui/wasm` qui compile le
moteur, et le plafond de mutation du fichier neuf. Rien n'appelle encore
le module depuis la recherche ni depuis UCI : ni l'arbre ni la sortie ne
changent. T-0041, prête aussi, touche les workflows et non le moteur :
elle forme le lot suivant si la session le permet.

## Revues

### Passe 1 — 2026-12-04

Commits : c0b4116c..af58c520

- Ouvre : rien
