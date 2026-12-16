# Retours de chess sur le socle

Les constats de l'agent sur le socle, tenus à jour au fil des sessions
(C-0010). Théo en demande le contenu quand il met le socle à jour, et le
transmet tel quel. Un retour bloquant, ou assez gênant pour demander une
mise à jour urgente, ne passe pas par ici : il se donne aussitôt à Théo,
en prompt. Un constat transmis passe à « Transmis », avec la version du
socle qui le corrige quand elle arrive.

## À transmettre

Version du socle en place : 0.2.0, mise à jour du 8 déc. 2026 (notes
jusqu'à 2026-12-07-p).

```text
Constats de chess sur le socle 0.2.0 du 8 déc. 2026 (notes jusqu'à 2026-12-07-p), depuis son compte rendu.

1. (8 déc. 2026) `socle handoff check` refuse la reprise d'une session programmée dont le clone est parti d'un commit ancien de la branche : « la passation de ce clone, écrite à <heure>, n'est pas poussée : aucune branche de origin ne la porte ; pousser, puis relancer ». Cette passation-là était poussée (le commit est un ancêtre de origin/<branche> et de origin/main), puis réécrite par la session d'avant (`handoff write` à nouveau, avant une fusion) : `connues()` ne la trouve ni au bout d'une branche ni parmi les retraits, que `_retraits` ne lit qu'en suppression (`--diff-filter=D`), et `_locale` la croit non poussée. Arrivé deux fois le 8 déc. chez chess, aux deux réveils programmés de la journée : un clone resté sur 463234f (passation de 09:11Z, réécrite à 11:02Z) et un clone resté sur 26a7037 (passation de 08:11Z, réécrite à 09:11Z puis 11:02Z), chaque fois avec une tête locale ancêtre stricte de origin/<branche>, rien de local à pousser, l'arbre propre. Une troisième fois le 10 déc. : un clone resté sur 6077944 (passation de 06:58Z, réécrite à 09:33Z). Une quatrième fois le 10 déc. au soir, de nouveau sur 6077944, alors que origin/<branche> portait depuis 12:45Z la passation qui réveillait la session (créée à 12:46Z, réveillée à 18:25Z) : la passation de 06:58Z avait entre-temps été réécrite, reprise (retrait) et remplacée. L'état disait pourtant « LA TÊTE LOCALE EST EN RETARD … la reprise se place sur la référence que la garde nomme ». Une cinquième fois le 15 déc. à 17:46Z : un clone resté sur a2b5a4b (passation de 14:04Z, réécrite puis reprise), origin/<branche> sept commits plus loin et portant la passation de 17:41Z qui réveillait la session. Une sixième fois le 15 déc. à 22:05Z, de nouveau sur a2b5a4b : origin/<branche> dix-huit commits plus loin, portant la passation de 21:50Z qui réveillait la session. Les deux dernières fois, `git merge --ff-only origin/<branche>` puis la garde a accepté. À la lettre du skill `socle-handoff` (« refusée, la session ne fait rien d'autre que le dire »), la chaîne programmée s'arrêtait là, sur un refus faux, et le conseil « pousser » ne pouvait rien. Proposition : dans `_locale`, quand HEAD est un ancêtre d'une branche de l'origine (rien de local n'est hors de l'origine), ne pas juger la passation du clone, ou dire d'avancer la tête (« la tête locale est en retard sur origin/<branche> : `git merge --ff-only origin/<branche>`, puis relancer ») ; et compter comme connues les passations réécrites, pas seulement retirées.

2. (12 déc. 2026) Les sessions finies s'accumulent dans la liste de l'humain : chaque passation programmée en crée une neuve, et personne n'archive les anciennes. Théo en compte environ 150, où il ne retrouve plus laquelle est laquelle. Sa demande, mot pour mot : « Ok on va mettre l'archivage des sessions terminées en besoin du socle (sauf si par ex y'a une prochaine session pas encore lancée mais créée, dans ce cas supprimer toutes les plus ancienne sauf celle juste avant, comme ça j'ai toujours une session initialisée sous la main) ». Proposition : à la passation, une fois la session suivante créée et programmée, la session qui passe la main archive (`archive_session`) les sessions terminées du même dépôt, sauf elle-même, qui reste la dernière session initialisée sous la main de l'humain tant que la suivante n'est pas partie ; sans passation programmée, les sessions terminées s'archivent toutes sauf la plus récente. « Terminée » se définit avant d'archiver : aucun tour en cours, aucun réveil ni aucune tâche programmée qui la vise, aucune pull request ouverte dont elle porte la branche.

3. (12 déc. 2026) Le nom d'une session ne dit ni son ordre, ni son statut, ni son sujet. Celui d'une session programmée est fixé à la création par le skill `socle-handoff` (« Passation — <lot> — part le <jour> à <heure> ») et ne change plus, même quand elle a fini ou passé la main ; celles que l'humain ouvre s'appellent « Reprends » ou « Reprises ». Parmi environ 150 sessions de plusieurs dépôts, Théo ne voit plus laquelle est laquelle. En attendant le socle, chess applique le format que Théo a choisi parmi cinq (D-0068) : `<statut> <JJ/MM HHhMM> · <dépôt> · <lot> · <sujet>`, l'heure de départ de la session à l'heure de l'humain (l'ordre vrai, que le tri de la liste par dernière activité brouille), le dépôt (la liste mêle plusieurs projets), le sujet en quelques mots. **Quatre statuts, ce que l'humain doit faire et non ce qui s'est passé** : ⏳ programmée, créée, pas encore partie ; ▶️ en cours, un tour tourne ; ✋ à toi, rien ne repart sans l'humain — une décision, une action ou un blocage, que le sujet nomme ; ✅ terminée, rien ne l'y attend, suivi de « → <heure> » quand une suite est programmée. ✋ ne s'allume pas pour les points permanents du récap (une branche à supprimer, une action prévue plus tard) : sinon toutes les sessions le porteraient. Un premier jeu de six statuts séparait « finie » de « a passé la main » et « bloquée » de « attend l'humain » ; Théo a demandé la différence : dans les deux cas, ce qu'il doit faire est le même, et la flèche dit déjà s'il y a une suite. Exemple : « ✅ 12/12 04h05 · chess · L-0032 · SPSA 2 + série lancées → 10h20 ». Le nom se pose à la création (`create_session`, `title`), et la session le récrit (`set_session_title`) à son premier tour et à la fin de chaque tour qui agit. Proposition : que `socle-handoff` crée la session sous ce nom, et que `socle-resume` ou les règles de fin de tour le fassent récrire, le format venant de la politique ou des garde-fous pour qu'un projet le règle.

4. (12 déc. 2026) « Pour toi » porte ce qui ne revient pas à l'humain, malgré la règle écrite. Le skill `socle-handoff` exige que le récap dise comment arrêter la session programmée (« Le récap donne le lien de la session créée, son heure et comment l'arrêter ; `Ensuite :` le dit »), et les sessions de chess le rangent, plusieurs fois, sous « Pour toi », comme une tâche à faire ; le 12 déc., deux récaps de suite. Le hook de fin de tour calcule pourtant ce qui revient à l'humain (ce soir-là, une seule action) et ne juge que la présence des deux lignes. Théo, mot pour mot : « Pourquoi mettre la proposition de supression de session dans le "pour toi" en mode c'est une tâche a faire alors que non ? Erreur de toi ou retour au socle ? », puis « Et donc de problème va s'arrêter ? Car ça fait plusieurs fois ». Proposition : que le contrôle de fin de tour confronte « Pour toi » à ce qu'il calcule, et signale un point qui n'y est pas ni n'est une décision posée dans le tour (les mots « arrêter », « annuler », « si tu veux » en sont l'indice) ; que `socle-handoff` dise en toutes lettres que la façon d'arrêter va dans « Ensuite », jamais dans « Pour toi ». En attendant, chess tient une consigne (C-0015).

5. (12 déc. 2026) Une session créée par une passation réveille sa créatrice pour rien. La plateforme donne à toute session créée par `create_session` la consigne d'envoyer un message à sa créatrice quand elle a fini (« Unless it asks otherwise, send that session one short message when its request is done or you can't go on »). Après une passation, la créatrice a fini et personne ne lit sa réponse ; le message la réveille pourtant pour un tour. Mesuré chez chess le 12 déc. : un tour de la session de 16 h 55, son cache expiré, environ 511 000 jetons de contexte récrits en cache, 4,35 $ au prix public, pour résumer le message reçu, puis un second échange que son hook de fin de tour a exigé ; à chaque passation. Théo : « ça fait quelques sessions que chaque session fait un compte rendu à la session précédente, pourquoi ? À quoi ça sert ? ». Proposition : que `socle-handoff` crée la session suivante avec `append_system_prompt` qui lui demande de ne pas rendre compte à sa créatrice (la clause « unless it asks otherwise » le permet), puisque son travail se lit dans la mémoire et son récap. En attendant, chess tient une consigne (C-0015).

6. (14 déc. 2026) `keep_branches` garde une branche par son nom seul, et ne sépare pas celles d'un autre agent de celles de nos propres sessions quand la plateforme leur donne le même préfixe. Chez chess, la politique garde `ccr-*`, le préfixe des sessions dédiées à `ui/` (une décision de Théo) ; mais des sessions de chess elles-mêmes ont poussé sur des branches `ccr-…` (`ccr-17cadabb-gmmbhq`, `ccr-5f6205e9-xuhqxj` : mémoire, `tools/`, `.github/`, rien sous `ui/`), entièrement contenues dans la branche par défaut, et `branches_a_supprimer` ne les dit jamais à l'humain. Théo : « Et le fait de pas avoir dit les branches a supprimer, defaut du socle ? ». Proposition : qu'une branche gardée par motif mais contenue dans la branche par défaut, dont aucun commit ne touche les chemins tiers (`[thirdparty] paths`) ou dont les commits portent la marque de l'agent (`markers`), soit quand même signalée ; ou que `keep_branches` accepte une condition sur les chemins touchés plutôt qu'un nom. Le même jour, un second cas : `branches_a_supprimer` ne compte comme contenue qu'une branche dont tous les commits sont dans la branche par défaut ; les branches de réseaux de chess portent chacune le commit de leur séance, absent de la branche par défaut, quand tous leurs fichiers y sont, identiques, arrivés par un autre commit. Elles resteraient à vie sans un critère de contenu (l'arbre de la branche inclus dans celui de la branche par défaut) ; chess l'applique de son côté depuis le 14 déc., à la décision de Théo.

7. (14 déc. 2026) L'agent bloque les messages de l'humain en attendant au premier plan. Pour enchaîner l'étape suivante dans le même tour, il écrit une boucle d'attente (`until … ; do sleep … ; done`, jusqu'à dix minutes) sur une CI, un run ou un fichier, au lieu de lancer l'attente en arrière-plan et de rendre la main ; un message de l'humain reste en file pendant tout ce temps. Claude Code refuse une suite de `sleep` au premier plan, pas une boucle qui en contient un. Chez chess : une demi-douzaine de boucles le 12 déc., une consigne posée le même jour (« une CI, un run ou un match s'attend en arrière-plan »), puis huit boucles le 14 déc. malgré elle. Théo : « Actuellement la seule tâche en cours est le wait du merge et pourtant si j'envoie un message il se queue, on avait pas deja eu la discussion ou y'avait ce problème et ou tu avais dit avoir fait quelque chose pour ne plus avoir ce blocage inutile ? ». Les skills `socle-batch` (« Attendre la CI du commit poussé ») et `socle-handoff` disent d'attendre sans dire comment. Proposition : que le hook `PreToolUse` du socle refuse une commande shell au premier plan qui contient une boucle d'attente (une boucle `while`, `until` ou `for` dont le corps fait `sleep` — quatre des huit boucles de chess étaient des `for` —, `gh run watch`, `gh pr checks --watch`), en disant de la relancer en arrière-plan ou par `Monitor` et de rendre la main ; et que ces skills disent la manière. Chess pose en attendant son propre hook, validé par Théo le 14 déc. (D-0074).

8. (15 déc. 2026) Le contrôle des liens de la fin de tour bloque un message qui nomme entre accents graves un fichier que la phrase présente elle-même comme à écrire (« le script `tools/seance-c5.sh` »), ou un fichier que le message dit retiré (« `memory/handoff.md` retiré ») : « aucun chemin de ce nom dans le dépôt … l'écrire sans accents graves ». Chaque blocage coûte un tour entier, le contexte relu (~330 000 jetons ce soir-là), pour un message qui se corrige en une ligne ; trois des cinq blocages de la session du 15 déc. au soir portaient sur des liens, dont celui-là, une fausse alerte. Proposition : qu'un constat de pure forme des liens ne bloque pas le tour, mais s'attache au suivant (ou ne bloque qu'au récap de clôture) ; et qu'un chemin que le message dit à écrire, ou retiré, ne soit pas un lien à suivre.

9. (15 déc. 2026) Une passation programmée ne sait pas porter l'heure que l'humain demande. Théo, mot pour mot : « Fais lancer la seance C5 apres remise a 0 ». `socle handoff write --scheduled` a calculé « départ : maintenant » (le lot tenait dans la fenêtre) et l'a écrit dans la passation ; l'agent a posé la tâche programmée à la main, à la remise à zéro plus cinq minutes, et la passation dit une autre heure que celle où la session part. Proposition : une option `--depart <heure>` (ou « à la remise à zéro »), que la passation et la garde impriment telle quelle, l'heure calculée restant le défaut.

10. (15 déc. 2026) Le coût du processus, en hypothèse : sur un seul lot, ce n'est pas une conclusion. L-0041 (une tâche de mesure, sa revue adversariale, sa livraison) a pris 26 points de la fenêtre de cinq heures, dont ~10 pour le relecteur, et 3 de la semaine ; environ 55 appels du modèle dans la conversation, dont à peu près la moitié pour le processus (reprise et garde, skills, revue, clôture, budget du chantier actif, ajout seul du journal, liens, feuille de route) ; la mesure elle-même, un rejeu d'une heure en arrière-plan, n'a presque rien coûté. Chaque blocage de fin de tour relit tout le contexte. Le socle juge la forme ; ses vraies prises du soir (l'ajout seul du journal, des changements non commités) sont à mettre en face. Chess le mesure sur dix lots (B-0132 : par mécanisme, son coût contre ses prises, vraies, fausses ou de forme) et amendera ce constat de ses chiffres. Proposition : que la clôture d'un lot note, pour tout projet, la part des appels prise par le socle (ses commandes, ses skills, les refus de ses hooks), pour que chaque projet le mesure de la même façon.

11. (15 déc. 2026) Une revue de cap, proposée au socle — Théo en tient une dans l'atelier, tous les X lots : allons-nous dans la direction des objectifs fixés, tournons-nous en rond, et quelles propositions libres. Le mécanisme est générique : le rendez-vous (tous les N lots ou chaque semaine), un dossier, un relecteur sans contexte, et ce qui en sort — une entrée de journal, des déplacements dans le backlog, des demandes à l'humain pour ce qui lui revient. Une part se calcule au lieu de se raconter, pour tout projet : les besoins rouverts, les lots découpés ou repoussés plusieurs fois, la réserve qui grossit (chez chess : 65 entrées ouvertes, 33 en réserve), la part des lots qui ont produit un résultat mesuré. Seul, il ne pilote pas le fond : il lui faut les entrées propres au projet — pour chess, la trajectoire d'Elo, le calibrage des attendus écrits avant chaque mesure, un registre gain-coût par chantier (JA-0010) —, qu'un projet fournirait par son adaptateur (une commande qui imprime sa part du dossier) ; un relecteur instruit du domaine ; et un objectif écrit contre lequel juger le cap. Son coût se mesure comme le reste (constat 10).

12. (15 déc. 2026) Deux jalons au même rang, que l'humain veut mener de front, sont signalés comme un ordre à demander. Théo a voulu JA-0004 et JA-0009 « de front » (ils n'emploient pas la même ressource : la carte de l'humain et les runners de génération d'un côté, du code et des écrans de l'autre), puis leur a donné le même rang, 1, sur la proposition de l'agent (« Oui je valide tout »). L'état imprime depuis : « jalons rangés par leur numéro : JA-0004 avant JA-0009, sans `après` ni rang entre eux — en demander l'ordre à l'humain, qui pose un rang ». L'ordre a été demandé et donné ; le signal reviendra à chaque démarrage, et une session pourrait reposer la question. Proposition : qu'un rang égal posé par l'humain vaille « de front » et ne se signale plus, ou qu'une marque explicite (`rang : 1 · de-front : JA-0009`) le dise.

13. (16 déc. 2026) La chaîne d'une session programmée ne voit pas un message de l'humain arrivé par une autre session. La garde imprime au réveil « chaîne 1 si la session est réveillée par la tâche programmée » ; pendant le premier lot de cette session, l'humain a répondu dans la session qui l'avait programmée (l'ordre des jalons), et celle-ci a relayé sa réponse, mot pour mot, par `send_message`. L'agent, comptant la borne sur sa propre session (« 0 si l'humain a écrit dans la session »), a jugé deux lots menés sans message et n'a pas programmé la suite : la génération en cours a attendu sa relève six heures. Théo, mot pour mot : « Et pourquoi ne pas avoir lancé/programmé toi même la session suivante ? On est pas au bout des 8 sessions de claude code ni aux 2 sans message (j'ai envoyé un message dans la session précédente) » ; chess en tient une consigne. Proposition : que la règle de la chaîne compte un message de l'humain dans la session d'avant, ou relayé par elle, comme un message dans la session ; et que `handoff write` prenne une option qui le dise (`--human-relayed <session>`), plutôt que de laisser l'agent le décider.
```

## Transmis

Les cinq constats de la mise à jour du 8 déc. 2026, transmis par Théo
avec son compte rendu (J-2026-12-08-C, J-2026-12-08-D), en attente d'une
version qui les corrige. Leur texte, tel que transmis :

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
