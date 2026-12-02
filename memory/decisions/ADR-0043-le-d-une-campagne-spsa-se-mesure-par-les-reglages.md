<!-- socle: couche=decisions zone=publique -->
# ADR-0043 — Le θ d'une campagne SPSA se mesure par les réglages du seul candidat dans match.yml, pas par un commit révoqué

> statut : acceptée · date : 2026-12-02 · ref : B-0017@2655effc, T-0032@eddeb5e0, ADR-0038@280dd26c, ADR-0034@5c4bfdae, J-2026-12-02-Z@3d94f57f · lu : decisions@d6fd9dc3

## Contexte

B-0017 voulait le `θ` final de la première campagne SPSA « sur un commit
révoqué aussitôt », mesuré par `match.yml` contre `main`, comme tout
candidat. Écrit le 2 déc. 2026 (J-2026-12-02-Z), ce commit ne passe pas
`tools/verify.sh` : six tests échouent, aux tests debug comme release,
sans qu'aucun ne dise une règle du jeu violée ni un coup illégal.
- Quatre tests de `engine/src/search.rs` figent des valeurs relevées sur
  les défauts des réglages : la marge de futilité à la profondeur 1, 160 ;
  le bonus d'historique, 125 à la profondeur 2 ; la fenêtre d'aspiration
  de la faite main, 25 ; la profondeur où une capture qui perd 880 cesse
  d'être élaguée, 9. Ils tiennent les formules contre les mutants, et
  tout `θ` qui bouge leurs constantes les fait tomber.
- Un cinquième, `les_extensions_singulieres_allongent_l_arbre`, assert une
  propriété sur le banc à la profondeur 9, à la faite main, et le `θ` la
  renverse : 257 247 nœuds avec les extensions, 268 349 sans. Celui-là
  n'est pas une valeur recopiée : à l'adoption, il demande l'une des deux
  réponses honnêtes d'`AGENTS.md` — reformuler un test qui mesurait autre
  chose, ou contraindre la valeur s'il avait raison.
- Le registre de l'attic : trois rustines (C72 à C74) s'ancrent sur la
  ligne de la référence du banc, que tout candidat qui change l'arbre
  récrit ; leur colonne « s'applique » deviendrait fausse le temps du
  candidat.
- Écrire le `θ` dans les défauts de `search.rs` ferait tomber en plus le
  test du pilote qui confronte `tools/spsa/n19.txt` aux défauts.

Changer ces valeurs attendues demande une demande validée (politique
d'autonomie, point 2) : à chaque campagne, la mesure attendrait Théo,
pour des tests qu'il faudra changer seulement si le `θ` gagne. Or les
réglages SPSA entrent par des variables `SR_<NOM>` à la compilation
(`reglage!`) : un `θ` n'est pas un code neuf, c'est un binaire de plus du
même code. Le même `θ`, posé par ces variables ou écrit dans les défauts,
rend le même binaire : 85 436 nœuds au banc des deux façons, et la même
section `.text` à l'octet près (J-2026-12-02-Z).

## Décision

Le `θ` d'une campagne SPSA se mesure par l'entrée `reglages_candidat` de
`match.yml` : les variables `SR_<NOM>=<entier>` posées à la compilation
du seul candidat, le candidat et la référence étant le même commit. Le
workflow refuse une variable mal formée, un nom qui n'est pas un
`reglage!` du commit (le moteur l'ignorerait en silence) et deux
binaires identiques. Le reste du protocole ne change pas : l'attendu, le
critère et la puissance écrits avant (skill `lancer-un-match`), le
verdict par `rendre-un-verdict`. Le SHA mesuré est celui de la
référence, sur `main`, et les réglages sont dans le nom du run, son
résumé et le journal : rien à rendre atteignable par une fusion.

**Si le `θ` gagne**, son adoption l'écrit dans les défauts de
`search.rs`, et les tests qui figent les valeurs changent avec lui, par
une demande validée posée au verdict : c'est le moment où leur
changement a un objet.

Décidée par l'agent : réversible et mesurable, elle ne touche à aucun
garde-fou du socle ni à la façon de juger un match (ADR-0038@280dd26c).

## Modèle de menace

L'entrée desserre un refus — le même commit des deux côtés — et en pose
quatre. Seul qui peut écrire dans le dépôt lance `match.yml` : la menace
n'est pas un adversaire, c'est un match qui mesure autre chose que ce
qu'on croit, et se lit comme un verdict.

Ce que les gardes arrêtent :
- **un nom qui n'est pas un `reglage!` du commit du candidat** — mal
  écrit, ou une constante ordinaire : `option_env!` l'ignorerait, les
  deux binaires différeraient par les autres réglages, et le `θ` mesuré
  ne serait pas celui qu'on croit. Refusé sur le source de ce commit,
  par la forme `    NOM: type = défaut` du corps d'un `reglage!`, qu'une
  constante ordinaire, précédée de `const`, ne prend pas ;
- **un `θ` qui ne change rien** (des valeurs égales aux défauts) : deux
  binaires identiques, comparés au `md5`, rendraient 0 Elo ; refusés
  comme deux commits différents qui rendent le même binaire ;
- **un mot mal formé**, dont un texte qui s'exécuterait dans le shell :
  chaque mot doit être `SR_<MAJUSCULES>=<entier>`, découpé sans
  développer les jokers, et l'entrée n'atteint le script que par
  l'environnement, jamais interpolée ;
- **un réglage donné deux fois**, dont `env` garderait le dernier sans
  le dire ;
- **le même commit sans réglages** reste refusé comme avant.

Ce qu'elles laissent passer :
- une valeur hors de la plage d'une campagne : `match.yml` ne lit pas
  `tools/spsa/`, et mesurer hors plage est un choix légitime ; une valeur
  hors du type arrête la compilation (`reglage!`) ;
- une valeur qui, combinée, ne change qu'une partie de l'arbre : le
  match la mesure telle quelle ;
- un `reglage!` écrit ailleurs que dans `engine/src/search.rs` : refusé
  à tort, jamais accepté à tort — à étendre le jour où il en existe un ;
- les réglages de la référence : il n'y en a pas, la référence se
  compile toujours à ses défauts.

## Conséquences

- Plus de commit candidat ni de révocation pour un `θ` ; plus de
  rustine à l'attic pour lui, le `θ` vivant au journal et au nom du run.
- Une campagne future (B-0017, « refait à chaque réseau ») se mesure le
  jour même où elle finit, sans attendre de réponse.
- Un réglage qui n'est pas un `reglage!` ne passe pas par là : il reste
  un candidat ordinaire, sur un commit révoqué.
- Pour la défaire : mesurer de nouveau par un commit révoqué, et retirer
  l'entrée de `match.yml` ; aucun verdict rendu par elle ne change, le
  binaire étant le même.
