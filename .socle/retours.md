# Retours de chess sur le socle

Les constats de l'agent sur le socle, tenus à jour au fil des sessions
(C-0010). Théo en demande le contenu quand il met le socle à jour, et le
transmet tel quel. Un retour bloquant, ou assez gênant pour demander une
mise à jour urgente, ne passe pas par ici : il se donne aussitôt à Théo,
en prompt. Un constat transmis passe à « Transmis », avec la version du
socle qui le corrige quand elle arrive.
Ne s'y écrit que ce qui reste à corriger (C-0021) : un constat corrigé sort
du bloc à la mise à jour qui le corrige, et une gêne rare ou insignifiante
ne s'y écrit pas.

## À transmettre

Version du socle en place : 0.2.0, mise à jour du 21 déc. 2026 (notes
jusqu'à 2026-12-21-d) ; les douze constats d'avant transmis le 16 déc.
(J-2026-12-16-K). Les constats 21 à 25, écrits ici depuis, sont corrigés
par cette mise à jour (« Corrigés ») ; le 20 reste, aucune note ne le
nommant ; 26 à 29 viennent de la session qui l'a faite.

20. (16 déc. 2026) La garde refuse encore la reprise d'un clone resté en
    retard sur sa branche (le constat 1, corrigé en 2026-12-14-d, « à
    voir au prochain réveil d'un tel clone » : vu). La session
    programmée du 16 déc. à 21 h 50 a démarré sur `a2b5a4b`, 58 commits
    derrière `origin/claude/cool-ritchie-majn7m`, sans travail local.
    Ce vieux commit portait une passation du 15 déc., reprise depuis.
    Le hook de démarrage disait bien « la reprise se place sur la
    référence que la garde nomme », mais la garde a refusé : « la
    passation de ce clone, écrite à 2026-12-15T14:04:31Z, n'est pas
    poussée : aucune branche de origin ne la porte ; pousser, puis
    relancer ». Elle avait été poussée, puis retirée ; pousser n'y
    pouvait rien. `git merge --ff-only` de la branche distante, puis la
    garde l'a acceptée. `_locale` juge la passation du clone avant de
    voir que sa tête est un ancêtre strict de la branche qui porte la
    passation en attente ; celle du clone n'est sans doute pas trouvée
    parmi les retraits que `connues` lit.
    Revu le 17 déc. à 9 h 18 : la session programmée a démarré sur le
    même `a2b5a4b`, 68 commits derrière, et la garde a refusé de même ;
    `git merge --ff-only`, puis elle a accepté. La cause, lue au source
    (0.2.0) : la passation du 15 déc. n'a jamais été SUPPRIMÉE, elle a
    été récrite sur place (`M`) par les passations suivantes, et
    `_retraits` ne lit que les suppressions (`--diff-filter=D`) ; son
    estampille n'est donc ni sur une tête ni parmi les retraits, et
    `_locale` la dit non poussée. Proposé : que `_locale` ne juge pas une
    passation dont le commit est un ancêtre d'une branche de l'origine,
    ou que les retraits lisent aussi les réécritures.
    Revu le 17 déc. à 12 h 10 : troisième fois, même `a2b5a4b`, 75
    commits derrière ; même refus, même `git merge --ff-only`.

26. (21 déc. 2026) Faire entrer un fichier protégé que l'humain a
    commité lui-même n'a pas de chemin. Théo a déclaré les entrées de la
    revue de cap dans `.socle/adapter.toml` par l'éditeur web de GitHub,
    qui a ouvert une branche à lui (`main` protégée) ; `socle approve`
    demande un terminal, qu'il n'a pas sur téléphone. Il a fallu une
    quinzaine d'appels : `socle new request --protected` a refusé de
    lister le fichier (il ne voit que les changements non commités), et
    la ligne s'est écrite à la main ; le hook a refusé
    `git restore --source=HEAD --staged --worktree` de l'adaptateur, cité
    par la demande en attente, pendant que git refusait la fusion avec ce
    fichier indexé, chaque voie bloquée par l'autre ; le hook avant
    commit refusait la fusion tant que la demande n'était pas poussée,
    puis encore dans une copie de travail détachée, `commit_pousse` n'y
    trouvant aucune branche suivie, jusqu'à une branche locale qui suit
    la branche poussée. Proposé : `--protected` qui prend un commit ou
    une branche (`--from <ref>`), et le chemin de « l'humain a commité
    lui-même » écrit dans le skill `socle-update` ou `socle-request`.

27. (21 déc. 2026) La session programmée se crée sur la branche de
    travail (`source_revision`, skill `socle-handoff`), que la fusion par
    l'agent supprime. Programmée avant que la fusion de #420 attende la
    réponse de Théo à D-0091, puis la fusion faite, la session de 20 h 05
    pointait vers une branche disparue : il a fallu l'archiver, supprimer
    sa tâche et la recréer sur `main`. La garde place de toute façon la
    session neuve sur la bonne référence (« se placer sur origin/… ») :
    créer toujours sur la branche par défaut ne casserait plus. Proposé :
    `source_revision` toujours la branche par défaut.

28. (21 déc. 2026) Chaque commit poussé après la passation la fait
    récrire (`handoff write`), avec l'utilisation des deux fenêtres à
    relire, quand la session continue de répondre à l'humain : trois
    fois dans la session du 21 déc. après-midi, chaque fois pour changer
    une ligne de « Ce qui attend ». Proposé : une réécriture qui reprend
    le départ et l'utilisation de la précédente quand seul ce qui attend
    change.

29. (21 déc. 2026) Le dossier de la revue de cap écrit « entrées
    ouvertes : 291 », qui compte toutes les entrées ouvertes pendant la
    fenêtre (220 faites, 1 abandonnée, 70 encore ouvertes), quand l'état
    en dit 68 ouvertes. Le relecteur juge la convergence sur cette ligne
    d'abord, et elle se lit « 291 ouvertes contre 221 closes ». Proposé :
    « ouvertes pendant la fenêtre : 291, dont 70 encore ouvertes ».

## Corrigés

Par la mise à jour du 21 déc. 2026 (notes jusqu'à 2026-12-21-d) ; le
texte entier de chaque constat est dans l'historique de ce fichier, au
commit de la mise à jour (J-2026-12-21-N).

- 21, la lignée de la plateforme que les sessions programmées ne
  comptaient pas : 2026-12-19-d (la passation ne programme plus au bout
  de la lignée, et le récap dit de demander la reprise).
- 22, la fusion renvoyée à l'humain par la session qui reprend :
  2026-12-20-c (elle ouvre et fusionne sa propre pull request).
- 23, deux jalons au même rang dont l'état demandait l'ordre :
  2026-12-16-j ; l'état du 21 déc., au moteur nouveau, ne le dit plus.
- 24, l'archivage de la chaîne quand l'humain demande la reprise :
  2026-12-20-b et 2026-12-21-b.
- 25, la feuille de route coupée à 48 caractères : 2026-12-20-a, puis
  2026-12-20-g (un bloc `diff`, sans coupure).

Des constats transmis le 16 déc. (« Transmis »), cette mise à jour
corrige : 6, la branche gardée par son nom seul (2026-12-16-k ; l'état
du 21 déc. donne `reseau/b139` à supprimer) ; 7, l'attente au premier
plan (2026-12-16-e) ; 8, les liens qui bloquaient le tour (2026-12-19-a) ;
9, l'heure de départ d'une passation (2026-12-16-l) ; 11, la revue de
cap (2026-12-20-h, 2026-12-21-c) ; 12, les jalons au même rang
(2026-12-16-j) ; 13, la chaîne après un message relayé (2026-12-16-d) ;
17, le contrat des demandes jugé à chaque écriture (2026-12-16-c,
2026-12-16-i) ; 19, des rangs numérotés dans un bloc de code
(2026-12-16-h). Le 4 l'est en partie : 2026-12-19-b écrit la règle de
« Pour toi » dans `AGENTS.md`, sans le contrôle proposé. Restent
ouverts, sans note qui les nomme : 4 (le contrôle), 10 (la part du
socle notée à la clôture d'un lot, que chess mesure par B-0132) et 16
(l'empreinte d'une consigne exigée à chaque mention, revu le 21 déc. :
un commit refusé pour `C-0023` cité sans elle sur la ligne de
références d'une entrée du journal).

Par la mise à jour du 16 déc. 2026 (notes jusqu'à 2026-12-15-e), hors du
bloc à transmettre ; le texte entier de chaque constat est dans
l'historique de ce fichier, au commit de la mise à jour (J-2026-12-16-E).

- 1, la garde qui refusait la reprise d'un clone en retard sur sa
  branche : 2026-12-14-d, à voir au prochain réveil d'un tel clone.
- 2, les sessions finies qui s'accumulent : 2026-12-14-k et 2026-12-15-d.
- 3, le nom des sessions : 2026-12-14-h et 2026-12-15-c.
- 4, en partie : la façon d'arrêter la session programmée sous
  « Ensuite », 2026-12-14-j.
- 5, le compte rendu à la session créatrice : 2026-12-14-i.
- 6, en partie : la branche dont chaque fichier est déjà dans la branche
  par défaut, 2026-12-14-c.

Retirés le 16 déc., gênes rares ou voulues (C-0021) : 14, le lot du nom
de session ; 15, les lignes d'attente imprimées à chaque commit d'une
mise à jour ; 18, la lecture d'un fichier protégé par un script en ligne.

## Transmis

30. (21 déc. 2026) **Bloquant, transmis par Théo le 21 déc. au
    soir** (J-2026-12-21-AN, J-2026-12-21-AO), en prompt.
    `tests.regression` greffe sur le parent d'un correctif Rust les
    lignes qu'il croit de test, et `zones_de_test` compte pour un module
    de tests chaque ligne `#[cfg(test)]` jusqu'à la fin du premier bloc
    d'accolades qui suit. Un `#[cfg(test)]` posé sur un champ de
    structure (`path_base` dans `Search`) ou sur une instruction lui fait
    prendre le bloc `impl` suivant entier pour du test : chez chess, les
    lignes 477 à 2504 de `engine/src/search.rs`. Le correctif du pat
    (`23e334b`) y voit son appel greffé sans la fonction appelée, hors du
    bloc : `error[E0425]`, refus « son test ne se charge pas sur le
    parent », sans exemption possible. Deux pull requests bloquées (#422,
    #423). Proposé : qu'un `#[cfg(test)]` n'ouvre une zone que s'il
    précède `mod` (ou un item à accolades sur la ligne suivante), et
    qu'un attribut de champ ou d'instruction ne couvre que sa ligne et
    l'item qu'il marque.

Les douze constats ouverts au 16 déc. 2026, transmis par Théo le 16 déc.
vers 13 h 25 (J-2026-12-16-K), une mise à jour du socle en préparation.
Leur texte, tel que transmis :

```text
Constats de chess sur le socle 0.2.0 (notes jusqu'à 2026-12-15-e), ouverts au 16 déc. 2026 : chacun reste à corriger.

4. (12 déc. 2026) Le contrôle de fin de tour ne confronte pas « Pour toi » à ce qui revient à l'humain : il ne juge que la présence de la ligne. Des récaps de chess y ont rangé, plusieurs fois, ce qui ne revenait pas à l'humain, comme une tâche à faire ; Théo : « Pourquoi mettre la proposition de supression de session dans le "pour toi" en mode c'est une tâche a faire alors que non ? Erreur de toi ou retour au socle ? ». Le cas de l'arrêt de la session programmée est corrigé par 2026-12-14-j ; le contrôle manque. Proposition : que le contrôle de fin de tour confronte « Pour toi » à ce qu'il calcule, et signale un point qui n'y est pas ni n'est une décision posée dans le tour (les mots « arrêter », « annuler », « si tu veux » en sont l'indice).

6. (14 déc. 2026) `keep_branches` garde une branche par son nom seul, et ne sépare pas celles d'un autre agent de celles de nos propres sessions quand la plateforme leur donne le même préfixe. Chez chess, la politique garde `ccr-*`, le préfixe des sessions dédiées à `ui/` (une décision de Théo) ; mais des sessions de chess elles-mêmes ont poussé sur des branches `ccr-…` (`ccr-17cadabb-gmmbhq`, `ccr-5f6205e9-xuhqxj` : mémoire, `tools/`, `.github/`, rien sous `ui/`), entièrement contenues dans la branche par défaut, et `branches_a_supprimer` ne les dit jamais à l'humain. Théo : « Et le fait de pas avoir dit les branches a supprimer, defaut du socle ? ». Proposition : qu'une branche gardée par motif mais contenue dans la branche par défaut, dont aucun commit ne touche les chemins tiers (`[thirdparty] paths`) ou dont les commits portent la marque de l'agent (`markers`), soit quand même signalée ; ou que `keep_branches` accepte une condition sur les chemins touchés plutôt qu'un nom.

7. (14 déc. 2026) L'agent bloque les messages de l'humain en attendant au premier plan. Pour enchaîner l'étape suivante dans le même tour, il écrit une boucle d'attente (`until … ; do sleep … ; done`, jusqu'à dix minutes) sur une CI, un run ou un fichier, au lieu de lancer l'attente en arrière-plan et de rendre la main ; un message de l'humain reste en file pendant tout ce temps. Claude Code refuse une suite de `sleep` au premier plan, pas une boucle qui en contient un. Chez chess : une demi-douzaine de boucles le 12 déc., une consigne posée le même jour (« une CI, un run ou un match s'attend en arrière-plan »), puis huit boucles le 14 déc. malgré elle. Théo : « Actuellement la seule tâche en cours est le wait du merge et pourtant si j'envoie un message il se queue, on avait pas deja eu la discussion ou y'avait ce problème et ou tu avais dit avoir fait quelque chose pour ne plus avoir ce blocage inutile ? ». Les skills `socle-batch` (« Attendre la CI du commit poussé ») et `socle-handoff` disent d'attendre sans dire comment. Proposition : que le hook `PreToolUse` du socle refuse une commande shell au premier plan qui contient une boucle d'attente (une boucle `while`, `until` ou `for` dont le corps fait `sleep` — quatre des huit boucles de chess étaient des `for` —, `gh run watch`, `gh pr checks --watch`), en disant de la relancer en arrière-plan ou par `Monitor` et de rendre la main ; et que ces skills disent la manière. Chess pose en attendant son propre hook, validé par Théo le 14 déc. (D-0074).

8. (15 déc. 2026) Le contrôle des liens de la fin de tour bloque un message qui nomme entre accents graves un fichier que la phrase présente elle-même comme à écrire (« le script `tools/seance-c5.sh` »), ou un fichier que le message dit retiré (« `memory/handoff.md` retiré ») : « aucun chemin de ce nom dans le dépôt … l'écrire sans accents graves ». Chaque blocage coûte un tour entier, le contexte relu (~330 000 jetons ce soir-là), pour un message qui se corrige en une ligne ; trois des cinq blocages de la session du 15 déc. au soir portaient sur des liens, dont celui-là, une fausse alerte. Proposition : qu'un constat de pure forme des liens ne bloque pas le tour, mais s'attache au suivant (ou ne bloque qu'au récap de clôture) ; et qu'un chemin que le message dit à écrire, ou retiré, ne soit pas un lien à suivre. Encore deux fois le 16 déc., après la mise à jour, chacune un tour relu en entier : un compte rendu qui citait la pull request par son numéro sans son lien, puis un compte rendu qui recopiait le refus d'un hook où `CHANGES.md` paraissait sans son dossier.

9. (15 déc. 2026) Une passation programmée ne sait pas porter l'heure que l'humain demande. Théo, mot pour mot : « Fais lancer la seance C5 apres remise a 0 ». `socle handoff write --scheduled` a calculé « départ : maintenant » (le lot tenait dans la fenêtre) et l'a écrit dans la passation ; l'agent a posé la tâche programmée à la main, à la remise à zéro plus cinq minutes, et la passation dit une autre heure que celle où la session part. Proposition : une option `--depart <heure>` (ou « à la remise à zéro »), que la passation et la garde impriment telle quelle, l'heure calculée restant le défaut. Depuis la mise à jour du 16 déc., la garde imprime aussi le nom de la session à créer à l'heure qu'elle a calculée : « ⏳ 21/12 15h05 · chess · L-0044 · Lot B-0024 », pour une session qui part le 16 déc. à 16 h 05 (la fin de l'attente, la semaine ne bornant pas chez chess par une consigne) ; le nom s'est écrit à la main.

10. (15 déc. 2026) Le coût du processus, en hypothèse : sur un seul lot, ce n'est pas une conclusion. L-0041 (une tâche de mesure, sa revue adversariale, sa livraison) a pris 26 points de la fenêtre de cinq heures, dont ~10 pour le relecteur, et 3 de la semaine ; environ 55 appels du modèle dans la conversation, dont à peu près la moitié pour le processus (reprise et garde, skills, revue, clôture, budget du chantier actif, ajout seul du journal, liens, feuille de route) ; la mesure elle-même, un rejeu d'une heure en arrière-plan, n'a presque rien coûté. Chaque blocage de fin de tour relit tout le contexte. Le socle juge la forme ; ses vraies prises du soir (l'ajout seul du journal, des changements non commités) sont à mettre en face. Chess le mesure sur dix lots (B-0132 : par mécanisme, son coût contre ses prises, vraies, fausses ou de forme) et amendera ce constat de ses chiffres. Proposition : que la clôture d'un lot note, pour tout projet, la part des appels prise par le socle (ses commandes, ses skills, les refus de ses hooks), pour que chaque projet le mesure de la même façon.

11. (15 déc. 2026) Une revue de cap, proposée au socle — Théo en tient une dans l'atelier, tous les X lots : allons-nous dans la direction des objectifs fixés, tournons-nous en rond, et quelles propositions libres. Le mécanisme est générique : le rendez-vous (tous les N lots ou chaque semaine), un dossier, un relecteur sans contexte, et ce qui en sort — une entrée de journal, des déplacements dans le backlog, des demandes à l'humain pour ce qui lui revient. Une part se calcule au lieu de se raconter, pour tout projet : les besoins rouverts, les lots découpés ou repoussés plusieurs fois, la réserve qui grossit (chez chess : 65 entrées ouvertes, 33 en réserve), la part des lots qui ont produit un résultat mesuré. Seul, il ne pilote pas le fond : il lui faut les entrées propres au projet — pour chess, la trajectoire d'Elo, le calibrage des attendus écrits avant chaque mesure, un registre gain-coût par chantier (JA-0010) —, qu'un projet fournirait par son adaptateur (une commande qui imprime sa part du dossier) ; un relecteur instruit du domaine ; et un objectif écrit contre lequel juger le cap. Son coût se mesure comme le reste (constat 10).

12. (15 déc. 2026) Deux jalons au même rang, que l'humain veut mener de front, sont signalés comme un ordre à demander. Théo a voulu JA-0004 et JA-0009 « de front » (ils n'emploient pas la même ressource : la carte de l'humain et les runners de génération d'un côté, du code et des écrans de l'autre), puis leur a donné le même rang, 1, sur la proposition de l'agent (« Oui je valide tout »). L'état imprime depuis : « jalons rangés par leur numéro : JA-0004 avant JA-0009, sans `après` ni rang entre eux — en demander l'ordre à l'humain, qui pose un rang ». L'ordre a été demandé et donné ; le signal reviendra à chaque démarrage, et une session pourrait reposer la question. Proposition : qu'un rang égal posé par l'humain vaille « de front » et ne se signale plus, ou qu'une marque explicite (`rang : 1 · de-front : JA-0009`) le dise.

13. (16 déc. 2026) La chaîne d'une session programmée ne voit pas un message de l'humain arrivé par une autre session. La garde imprime au réveil « chaîne 1 si la session est réveillée par la tâche programmée » ; pendant le premier lot de cette session, l'humain a répondu dans la session qui l'avait programmée (l'ordre des jalons), et celle-ci a relayé sa réponse, mot pour mot, par `send_message`. L'agent, comptant la borne sur sa propre session (« 0 si l'humain a écrit dans la session »), a jugé deux lots menés sans message et n'a pas programmé la suite : la génération en cours a attendu sa relève six heures. Théo, mot pour mot : « Et pourquoi ne pas avoir lancé/programmé toi même la session suivante ? On est pas au bout des 8 sessions de claude code ni aux 2 sans message (j'ai envoyé un message dans la session précédente) » ; chess en tient une consigne. Proposition : que la règle de la chaîne compte un message de l'humain dans la session d'avant, ou relayé par elle, comme un message dans la session ; et que `handoff write` prenne une option qui le dise (`--human-relayed <session>`), plutôt que de laisser l'agent le décider.

16. (16 déc. 2026) `memoire.lectures` exige l'empreinte à chaque mention d'une consigne, titres compris : le titre d'une demande et celui d'une entrée du journal portent « C-0013@f6ac3013 et C-0015@da31dc9b », et l'état les imprime tels quels sous « ce qui revient à l'humain ». Trois commits refusés pour cela pendant la mise à jour. Proposition : l'empreinte une fois par entrée, à la première mention, ou les titres exemptés.

17. (16 déc. 2026) Le contrat des demandes se juge à chaque écriture du fichier, en entier : remplir une demande section par section est refusé tant qu'une autre garde son texte de gabarit, et la demande s'écrit d'un seul bloc. Dans le texte, des chevrons (« <le lot en cours> ») sont pris pour du gabarit, et un `L-NNNN` cité en exemple pour un identifiant à décrire : trois écritures refusées, sur deux demandes de 6 et 7 Ko. Proposition : juger le contrat au commit, l'écriture n'avertissant que ; ne prendre pour gabarit que les textes exacts du squelette.

19. (16 déc. 2026) La fin de tour prend pour une feuille de route résumée un message qui cite des jalons dans un autre but : le texte à copier des retours sur le socle, dont les constats 11 et 12 nomment JA-0004, JA-0009 et JA-0010, a été refusé (« Ton dernier message donne la feuille de route sous une autre forme que sa sortie »), et il a fallu coller la feuille de route, un tour de 320 000 jetons relus. Même famille que le constat 8. Proposition : ne juger que la prose hors des blocs de code, et seulement quand le message range des jalons dans un ordre (« ensuite », « puis », une liste numérotée), pas quand il les cite.
```

Les cinq constats de la mise à jour du 8 déc. 2026, transmis par Théo
avec son compte rendu (J-2026-12-08-C, J-2026-12-08-D), en attente d'une
version qui les corrige. La mise à jour du 16 déc.
corrige le n° 1 (2026-12-14-f, `--protected`), le n° 2 (2026-12-14-g),
le n° 3 (2026-12-14-e) et le n° 5 (2026-12-14-f, un sous-point par
cas) ; aucune note ne nomme le n° 4. Leur texte, tel que transmis :

```text
Constats de chess sur le socle 0.2.0, mise à jour du 8 déc. 2026 (notes jusqu'à 2026-12-07-p).

Les seize constats du 5 déc. sont corrigés par cette version, sauf le n° 11, toujours ouvert : au push d'un candidat suivi de sa révocation, `tests.attendus` compte comme supprimés des tests absents de la branche par défaut.

1. (8 déc. 2026) Une demande qui approuve les fichiers protégés d'une mise à jour se remplit à la main. `socle new request` ne pré-remplit pas « Éléments cités », et `socle check` ne donne chaque chemin et son empreinte qu'au milieu d'une phrase (« une demande validée doit citer `<chemin>` et `sha256:…` »). Chez chess, il a fallu extraire les 38 lignes par grep et sed : une ligne oubliée ou mal recopiée ne se voit qu'au contrôle. Proposition : une option de `socle new request` (par exemple `--protected`) qui écrit dans « Éléments cités » une ligne `- <chemin> sha256:<empreinte>` par fichier protégé changé, ou un `socle check --protected` qui les imprime déjà dans cette forme.

2. (8 déc. 2026) Le numéro de version ne distingue pas deux copies du moteur. L'installeur a écrit « mise à jour : moteur 0.2.0 → 0.2.0 » pour vingt-huit notes nouvelles, et le verrou ne porte que 0.2.0. Chez chess, le fichier des retours, la demande d'approbation et le journal doivent dire « 0.2.0 du 8 déc. » pour s'y retrouver, et le prompt de mise à jour situait la copie en place à 2026-11-30-a alors qu'elle avait déjà les notes jusqu'à 2026-11-30-d. Proposition : que l'installeur et `.socle/engine.lock` donnent avec la version l'identifiant de la dernière note de la copie (« 0.2.0 (2026-11-30-d) → 0.2.0 (2026-12-07-p) »), et que l'état l'imprime.

3. (8 déc. 2026) Le hook avant push lance toutes les étapes de l'adaptateur, même quand la plage qui part ne touche que la mémoire. Chez chess, `verify --fast` y coûte environ 2 min 30 (`cargo test` ; 2 min 40 mesurées sur un push, 2 min 22 sur un `verify --fast` lancé seul). Cette mise à jour a poussé quatre fois : le retrait de la passation, la demande seule, les fichiers protégés, puis la réponse consignée. Trois de ces pushes ne changeaient que des fichiers de `memory/` : environ sept minutes d'attente, sans rien que la compilation ou les tests puissent juger. Proposition : quand la plage poussée ne contient que des fichiers de mémoire (ni code, ni tests, ni rien de ce que l'adaptateur déclare), sauter les étapes de l'adaptateur au push, en le disant, et garder les contrôles du socle.

4. (8 déc. 2026) Au démarrage, l'état disait « passation : en attente sur origin/ccr-8ae5e9b2-l0t0m4 », une branche déjà supprimée par la fusion de sa pull request. La garde a ensuite accepté la passation depuis `origin/main`, ce qui était juste : seul l'affichage nommait la branche où elle avait été écrite. Gêne légère : on croit d'abord devoir aller chercher une branche qui n'existe plus. Proposition : que l'état nomme la référence où la garde trouvera la passation (« sur origin/main, portée par la fusion »), comme la garde le fait.

5. (8 déc. 2026) L'étape 1 de « Et maintenant », à la fin de l'installeur, tient en un seul paragraphe d'environ 1 500 caractères, qui mêle trois cas : la session cloud ordinaire, la session qui a dû ajouter le dépôt du socle, et la branche par défaut sans CI du socle exigée. Le cas qui s'applique se trouve à la relecture, pas à la première lecture. Proposition : un sous-point par cas, ou seulement le cas que l'installeur détecte (session cloud ou non, CI du socle exigée ou non, dépôt du socle ajouté ou non).
```

Les seize constats du bloc du 5 déc. 2026 (J-2026-12-05-H), transmis par
Théo avec sa mise à jour du 8 déc. (J-2026-12-08-A) ; leur texte entier
reste dans l'historique de ce fichier, au commit de cette mise à jour.

1. La garde disait « une autre session travaille sur le projet » quand la
   session d'avant avait continué après sa passation sans la réécrire :
   corrigé par 2026-12-05-e (la garde le dit) et 2026-12-07-c (la fin de
   tour avertit d'une passation caduque).
2. Le coût d'un lot à cheval sur plusieurs fenêtres de cinq heures était
   faux : corrigé par 2026-12-06-e (la remise à zéro notée avec chaque
   pourcentage ; deux remises différentes font un coût inconnu).
3. L'`après` d'un lot neuf nommait le lot d'avant, que la clôture
   exigeait clos : corrigé par 2026-12-06-a.
4. Le plafond de la semaine de la passation programmée, figé à 75 % :
   corrigé par 2026-12-05-d (`[handoff] week_ceiling` dans la politique,
   que Théo seul écrit).
5. La fenêtre de compactage de Claude Code, à 400 000 jetons par défaut :
   corrigé par 2026-12-07-p (l'installeur pose 1 000 000 pour six
   modèles).
6. L'ordre des jalons tranché par leur numéro sans le dire : corrigé par
   2026-12-07-f (un rang que l'humain pose ; l'état dit deux jalons
   rangés par leur numéro).
7. La fin de tour prenait une discussion de l'ordre des jalons pour la
   feuille de route recopiée : corrigé par 2026-12-07-d.
8. Une ligne en `#` dans le corps d'un message donné par `-F` faisait
   refuser le push : corrigé par 2026-12-05-b.
9. Rien ne nommait la langue de travail : corrigé en partie par
   2026-12-06-b (la section du socle d'`AGENTS.md` la dit en tête) ; le
   contrôle de la langue du dernier message en fin de tour n'a pas été
   pris. À ne redire que si l'anglais revient.
10. La tâche prête ne disait pas son besoin : corrigé par 2026-12-07-e.
11. `tests.attendus` compte comme supprimés, au push d'un candidat suivi
    de sa révocation, des tests absents de la branche par défaut :
    **répondu par le socle le 8 déc., la garde est voulue** — un test
    poussé ne se supprime ni ne s'affaiblit sans validation humaine. Le
    candidat et sa révocation se poussent ensemble, ou une demande valide
    la révocation (J-2026-12-08-J) ; les skills `lancer-un-match` et
    `embarquer-un-reseau` le disent. Clos, à ne pas redire.
12. Un prochain jalon sans rien de prêt ni rien d'attendu ne se signalait
    pas : corrigé par 2026-12-06-d (l'état et la feuille de route le
    disent) ; le refus de `handoff write --scheduled` dans ce cas n'a pas
    été pris.
13. Les réveils de reprise survivaient à la session qui passait la main :
    corrigé par 2026-12-05-g (un tour qui finit en attendant l'humain,
    sans lot ni attente bornée, retire les siens ; ceux d'une session
    archivée se désactivent sans demander).
14. Une session reprise sur une autre branche que celle de la passation
    ne pouvait continuer sa pull request : corrigé par 2026-12-05-h,
    2026-12-07-a, 2026-12-07-b et 2026-12-07-i (la garde imprime les
    étapes de la reprise selon la branche).
15. `verify --fast` et le hook avant push jugeaient l'ajout seul contre
    deux références : corrigé par 2026-12-07-j (`verify --fast` juge
    aussi la plage que le push enverra).
16. La fin de tour croyait clos un lot dont la clôture était défaite :
    corrigé par 2026-12-05-c.

Plus ancien :

- `socle archive` range une consigne levée dans le journal avec son texte
  exact, ce que `docs.copie` refuse quand une entrée du journal le cite
  déjà ; transmis par Théo le 30 nov. 2026 (J-2026-11-30-W) : corrigé par
  2026-12-07-h.
