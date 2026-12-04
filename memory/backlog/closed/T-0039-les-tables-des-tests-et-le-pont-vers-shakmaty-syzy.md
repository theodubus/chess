<!-- socle: couche=backlog zone=publique -->
# T-0039 — Les tables des tests et le pont vers shakmaty-syzygy, sans la recherche

> statut : fait · origine : J-2026-12-04-J · après : T-0038 · besoin : B-0058 · lu : backlog@c73946d7 · utilisation-début : 34 %, 14 % · ref : ce commit

Le premier pas d'ADR-0047@60cc8394 (points 1, 2 et 7), un commit sur le
moteur qui n'en change ni l'arbre ni la sortie : rien ne l'appelle encore
depuis la recherche ni depuis UCI, et l'option `SyzygyPath` n'est pas
déclarée — déclarée sans sondage, notre moteur échouerait à la sonde de
`classes.yml`.

**Les tables** : les dix fichiers à trois pièces du miroir que lit
`classes.yml` (`https://tablebase.lichess.ovh/tables/standard/`, dossiers
`3-4-5-wdl/` et `3-4-5-dtz/`). Le proxy de la session les refuse (403,
J-2026-12-04-I@144ffa25) : proposer d'abord l'ouverture de cet hôte
(`update_environment`, un besoin concret), que Théo approuve ; sinon,
l'artefact d'un job. Jamais les copies de python-chess, ni des tables
générées dans la session.

**Le pont** : un module de `engine/src/` qui charge des dossiers
(`std::env::split_paths`), convertit un `cozy_chess::Board` sans droit
de roque en `shakmaty::Chess` par les bitboards, sonde le WDL sous les
conditions du point 3 (pièces, horloge à zéro, sans roque), rend le coup
de `best_move`, et traduit un WDL en score et borne (point 4 ; `TB_WIN`
y est défini). Hors Unix et Windows, `Tablebase::new` n'existant pas, le
chargement répond que les tables n'y sont pas prises en charge (point 5).

## Fait quand

- [x] les dix fichiers sont dans un dossier `syzygy` sous `engine/tests/`, avec leur provenance écrite (hôte, date, listes de `syzygy1/tb` à `0bb8aee`), et un test confronte les seize derniers octets de chacun à la somme de la liste
- [x] `engine/Cargo.toml` dépend de `shakmaty-syzygy` `=0.28.1` et de `shakmaty` 0.30, `Cargo.lock` suit, et la CI est verte sur les quatre systèmes, `pages.yml` compris (les deux cibles WASI)
- [x] la conversion est confrontée au plateau de `cozy-chess` sur des positions exécutées avant d'entrer au test — sans roque, avec une prise en passant jouable et une sans pion preneur — : même nombre de coups légaux, même trait, même case de prise en passant quand elle se joue
- [x] les sondages sont confrontés aux tables sur des positions exécutées : KQvK et KRvK gagnés, KQvK où le roi prend la dame (nulle), KPvK gagné et nul, KBvK et KNvK nuls ; une position avec droits de roque, une à horloge non nulle et une à trop de pièces ne sondent pas ; une table absente ne rend rien sans paniquer
- [x] la traduction rend `TB_WIN - ply` en borne basse, son opposé en borne haute, `DRAW`, `DRAW + 1` et `DRAW - 1` exacts, chaque cas testé ; chaque fonction publique du module est nommée par un test
- [x] le fichier neuf est dans `.github/mutation-baseline.txt`, son plafond mesuré depuis un arbre vert avec sa raison, et dans la matrice de `.github/workflows/mutation.yml` (`couverture_mutation.rs` passe)
- [x] `bench` rend toujours 85 436 nœuds à la profondeur 7
