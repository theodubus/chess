<!-- socle: couche=backlog zone=publique -->
# T-0208 — Préparer la séance du mélange avec Leela : le fichier choisi, un réseau à 400 superlots contre n10r16h512g400, son script éprouvé au bac à sable

> statut : fait · origine : J-2026-12-30-D · besoin : B-0053 · lu : backlog@ab9a874f · ref : J-2026-12-31-T

La carte de Théo est libre depuis le 30 déc. à 4 h 06, et cette séance n'attend pas le verdict des menaces : son levier est les données. D-0133 la met avant l'entraînement long.

**Le réseau** : n10r16h512g400 à l'identique, architecture, recette et 24,00 G positions, plus des parties de Leela par `--melange` (`tools/nnue-train`, déjà écrit et testé). Une seule différence, donc un match direct contre lui.

**Le fichier reste à choisir** :
- *celui qu'on a*, `training_data.binpack`, 14,4 Go, T60 et T74 de 2021, sur le disque dur de Théo : en réglage fin il a perdu, −11,42 et −2,45 (J-2026-11-18-CU) ;
- *des parties plus récentes, relues par BT4* : le wiki de `official-stockfish/nnue-pytorch`, page « Training datasets », lue le 30 déc., nomme `vondele/linrock_relabel_1` et `linrock_relabel_2` sur Hugging Face, rescorées par le réseau `BT4-tf13tune` de Leela. C'est la source qui paie chez Alexandria (J-2026-12-26-BA). **Leur taille n'est pas lue** : l'environnement de session refuse `huggingface.co`, et il sert à tous les projets de Théo. La liste se lit depuis son portable, par une commande donnée au récap du 30 déc. ;
- *la part* : autant de passes sur les deux sources, donc le volume gardé de l'une contre celui de l'autre ; de l'ordre de 0,2 pour un fichier comme celui qu'on a.

**La liste est là** (J-2026-12-30-R) : vingt-cinq fichiers, un à cinq mois chacun, de 3 à 21 Go réduits. Reste à lire ce que `q`, `dd` et `sk` changent et la licence, puis à choisir.

**Lu le 30 déc. au soir**, page « Training datasets » du wiki de `official-stockfish/nnue-pytorch` : les deux jeux viennent de la « dernière passe de réétiquetage », par `xu-shawn/lc0`, branche `relabel_dual_stream_higher_batches`, réseau `BT4-tf13tune`. Elle ne dit ni la licence, ni `q`, `dd` ou `sk`, ni un Elo ; elle conseille d'entraîner d'abord sur des données de Stockfish, puis de reprendre sur celles de Leela, et dit que l'ordre des jeux compte. `robotmoon.com`, où elle renvoie pour le détail, est refusé par le réseau de session.

**Lu le 31 déc.** (J-2026-12-31-C), dans les commits de Stockfish : `dd` veut dire dédupliqué ; `min` garde des positions sans score, que `keep_binpack` écarte déjà ; `sk` n'est qu'une inférence, `q` reste inconnu, la licence aussi. Stockfish emploie ces données en réglage fin, pas en mélange depuis zéro.

**La base change** depuis que les menaces ont gagné : ce n'est plus n10r16h512g400 mais le gagnant à menaces, 384 ou 512 unités selon le match de T-0212, puisque c'est sur lui que l'entraînement long se fera. La séance coûte alors ~14 à 17 h de carte au lieu de ~9.

**Il manque deux choses avant d'écrire le script, le 31 déc.** (J-2026-12-31-L) : la licence et les noms exacts des fichiers, que Théo lit depuis son portable (T-0217), et la largeur, que dira le match de T-0212. L'échelle des scores n'attend rien : l'entraîneur l'ajuste sur un échantillon du fichier et refuse s'il n'y retrouve pas celle de Leela.

**Le 31 déc., la liste est là, pas la licence** (J-2026-12-31-O) : noms, tailles et empreintes dans `tools/references/leela-bt4-2026-12-31.txt` ; les deux jeux ne déclarent aucune licence, et Théo accepte de s'en servir (D-0141, J-2026-12-31-Q), avec la mention d'ADR-0030. Reste à choisir le fichier.

**À corriger dans le script** (J-2026-12-31-N) : l'essai de T-0212 annonçait 13 h 32, le vrai a pris 20 h 18. La durée s'estime sur le premier superlot du vrai, ou l'arrêt descend de trente heures annoncées à vingt.

## Fait quand

- [x] le fichier choisi, sa taille, sa licence et la place qu'il demande chez Théo, au journal (J-2026-12-31-T, J-2026-12-31-O)
- [x] l'attendu, la durée, le match et ce que chaque verdict décide, écrits avant de le lui proposer (J-2026-12-31-T)
- [x] le script de la séance éprouvé au bac à sable, sur le modèle de `tools/seance-b117.sh` : `tools/seance-b53.sh`
- [x] la séance proposée à Théo (T-0219)
