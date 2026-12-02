<!-- socle: couche=backlog zone=publique -->
# T-0030 — Passer classes.yml à un livre public équilibré, épinglé par son empreinte, l'ancien gardé sélectionnable

> statut : fait · origine : J-2026-12-02-L · besoin : B-0093 · lu : backlog@6500f181 · utilisation-début : 31 %, 56 % · ref : J-2026-12-02-W

Un commit : `.github/workflows/classes.yml` joue un livre public
équilibré, proche des conditions de la CCRL (des ouvertures générales de
douze coups au plus, où les blancs marquent de l'ordre de 55 %, contre
68,7 % sur `tools/book.epd`), téléchargé ou versionné, et **épinglé par
son empreinte** : le workflow refuse un fichier dont l'empreinte diffère.
`tools/book.epd` reste sélectionnable par une entrée du workflow, pour
rejouer une série passée dans ses conditions (D-0053). Le choix du livre
et sa part des blancs, quand elle est publiée, s'écrivent avant, au
journal. `classes.yml` est un fichier de CI protégé : le changement passe
par ce que la politique demande pour lui.

## Fait quand

- [x] `classes.yml` joue par défaut le livre public équilibré, et refuse ce livre si son empreinte n'est pas celle épinglée, constaté sur un run — run `46901066526` (`8moves_v3`, la valeur par défaut, passée telle quelle) : le témoin refusé par la fonction qui vérifie, le livre vérifié, 400 parties jouées ; le refus du vrai livre sous une empreinte fausse, rejoué hors run, sur l'étape extraite du workflow, par la session et par le relecteur (J-2026-12-02-W)
- [x] `tools/book.epd` reste sélectionnable par une entrée du workflow, constaté sur un run — run `46901072605`, `livre=book.epd`, 400 parties (J-2026-12-02-W)
- [x] le livre choisi, sa source, son empreinte et la raison du choix sont au journal, et `tools/README.md` les dit — J-2026-12-02-U, `tools/README.md`, « Situer le moteur »
