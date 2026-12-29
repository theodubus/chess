# ShallowRed UI

Application locale d’échecs avec React, TypeScript, Vite, Chessground et chess.js.
L’interface pilote le moteur exclusivement par l’adaptateur `Engine` et UCI.

## Démarrer

Une seule commande, depuis la **racine du dépôt** :

```sh
npm --prefix ui run dev
```

Depuis `ui/`, `npm run dev` fait la même chose. Installer les dépendances avec
`npm --prefix ui ci` au premier lancement. `npm start` dans `ui/` est un alias.

Ouvrir l’adresse affichée dans le terminal, par défaut `http://127.0.0.1:5173`.
Le lancement vérifie ShallowRed (protocole UCI et recherches légales), puis
ouvre le front et son pont privé ensemble. Le binaire par défaut est
`target/release/shallowred`, résolu depuis le dépôt, indépendamment du terminal.
S’il manque, compiler une fois depuis la racine :
`cargo build --release --bin shallowred`.

`Ctrl+C` ferme les deux services et leurs connexions moteur. Si le port est
occupé, le lancement échoue clairement au lieu de basculer sur 5174 en silence.
Fermer l’ancien terminal ou choisir explicitement un autre port :

```sh
npm --prefix ui run dev -- --port 5180
npm --prefix ui run dev -- --engine /chemin/absolu/vers/un/moteur
```

Le navigateur utilise `/engine/` sur la même adresse que le front pour HTTP
et WebSocket ; il ne dépend plus d’un port moteur 8787. Le pont reçoit un port
local libre et refuse les origines étrangères. Un autre moteur peut aussi être
défini par `CHESS_ENGINE`. Ne pas lancer `engine:bridge` en plus : cette ancienne
commande reste disponible uniquement pour les diagnostics du pont isolé.
Le transport reste réservé au développement local ; le déploiement de production
n’est pas choisi par cette interface.

### Choisir un moteur d’analyse, notamment Stockfish

Contre un humain, le moteur de jeu reste celui passé au pont. Dans « Options d’analyse » →
« Ajouter un moteur local », saisir le chemin absolu du binaire et cliquer
« Vérifier et ajouter ». Le pont vérifie le fichier exécutable, le nom UCI,
`uciok`, `readyok`, puis trois recherches (position initiale, camp noir,
position FEN). Il exige des évaluations et des coups/variantes légaux, avec
un délai limité ; tout échec refuse l’ajout. Ce test établit la compatibilité
avec l’interface, pas la force du moteur ni la sûreté de son exécutable.
Choisir uniquement un programme local de confiance.

Le nom UCI réel apparaît dans la liste, y compris pour ShallowRed. Les ajouts
sont sauvegardés dans `dev/engines.local.json` (ignoré par Git), sans redémarrer
le pont. Un binaire déjà déclaré est retesté puis sélectionné sans doublon.
Les refus gardent la sélection précédente. Le moteur de jeu n’est pas remplacé.

La configuration JSON au lancement reste possible, notamment pour les moteurs
nécessitant des arguments :
Chaque moteur peut rester à son emplacement actuel ; aucun dossier imposé ni
copie du binaire n’est nécessaire. Exemple pour le Stockfish installé sur Linux :

```json
[
  { "id": "stockfish", "label": "Stockfish", "command": "/usr/games/stockfish" }
]
```

Enregistrer ce tableau dans `moteurs.json`, puis démarrer depuis `ui/` :

```sh
npm run dev -- --engines moteurs.json
```

Le fichier peut contenir plusieurs moteurs avec des identifiants uniques et
un tableau `args` facultatif. Un chemin relatif contenant `/` est résolu par
rapport au fichier JSON ; un simple nom de commande est cherché dans le PATH.
`dev/engines.example.json` fournit l’exemple ci-dessus. Le pont expose seulement
les noms et identifiants pour les connexions UCI. L’ajout explicite transmet
un chemin absolu au formulaire de validation. Les requêtes d’ajout sont réservées
aux origines locales autorisées, en JSON, et le programme est lancé sans shell.
Après modification du fichier, relancer l’application puis « Actualiser les moteurs »
dans les options. Un moteur absent provoque une erreur explicite, sans substitution.

Le changement de moteur propose « Relancer l’analyse » et recalcule toute la
partie, sans mélanger les évaluations des moteurs. Le choix appliqué est mémorisé
pour les prochaines analyses. Le nom annoncé par le moteur UCI apparaît au-dessus
de la revue. Les annotations utilisent les mêmes règles, avec les évaluations
du moteur sélectionné ; aucun support MultiPV n’est requis.
[Documentation officielle de Stockfish](https://official-stockfish.github.io/docs/stockfish-wiki/Download-and-usage.html)
pour obtenir un binaire adapté au système. Aucun binaire Stockfish n’est livré dans l’UI.

## Version web (GitHub Pages)

Un chemin de plus, pour essayer sans rien installer : la même interface, avec
ShallowRed compilé en WebAssembly et exécuté dans le navigateur, ordinateur ou
téléphone. Publiée par `.github/workflows/pages.yml` à chaque changement du
moteur, du réseau embarqué ou de l’interface sur `main`. Le chemin principal
reste le clone du dépôt et `npm run dev`.

**Le moteur ne change pas d’un octet.** Rien dans `engine/` n’est écrit pour
le web (Théo, 27 oct. 2026). La page prend l’une de deux voies, au chargement :

| | voie à fils | repli |
|---|---|---|
| quand | navigateur récent, page isolée, SIMD | sinon |
| le moteur | **le binaire du moteur lui-même**, `engine/src/main.rs`, compilé pour `wasm32-wasip1-threads` — sa boucle UCI comprise | le pilote `ui/wasm`, qui n’emploie que l’API publique du moteur et recopie sa couche UCI |
| fils de calcul | `Threads`, jusqu’aux cœurs du navigateur | un seul |
| ponder | celui du moteur | par tranches de 150 ms, moins bon, et la page le dit |
| `stop` | celui du moteur | émulé : le Worker est remplacé |

**L’isolation.** La mémoire partagée qu’exigent les fils n’est donnée qu’à une
page servie avec les en-têtes COOP et COEP, que GitHub Pages ne permet pas de
poser. Un service worker les ajoute lui-même à chaque réponse du site
(`pages/coi-sw.js`, enregistré en tête de la page par
`pages/register-coi-sw.js`, en mode `pages` seulement) ; il ne fait rien
d’autre, ni cache ni réécriture. À la toute première visite, la page se
recharge une fois pour passer sous son contrôle. Sans service worker —
navigation privée de Firefox, contexte non sécurisé —, la page reste non
isolée et prend le repli. Une page isolée refuse les ressources d’autres
sites qui ne l’autorisent pas : le site n’en charge aucune, et une police ou
un script d’un autre domaine ajouté un jour devra s’y plier.

**Le moteur à fils** (`src/engine/web/threads/`). Chaque fil du moteur est une
instance du module dans un Worker, sur la même mémoire partagée.

- L’entrée standard est un anneau en mémoire partagée (`sharedInput.ts`) : le
  fil UCI y dort comme un processus sur son stdin, et lit `ponderhit` ou `stop`
  pendant qu’un autre fil cherche.
- Un Worker ne démarre qu’une fois que son créateur rend la main à sa boucle
  d’événements, ce que les fils du moteur ne font jamais. La **page** crée donc
  tous les Workers d’avance — un fil UCI et un pool — et lancer un fil, c’est
  réserver un Worker libre du pool en mémoire partagée et le réveiller
  (`threadRuntime.ts`). Le transport agrandit le pool avant de transmettre
  `setoption name Threads`.
- Un Worker qui ne se charge pas, que le navigateur refuse, ou un moteur muet
  pendant quinze secondes : le démarrage échoue, tous les Workers s’arrêtent et
  la page prend le repli (`src/engine/WebEngine.ts`).
- L’horloge part d’une origine commune à tous les Workers
  (`performance.timeOrigin`) : une échéance posée par un fil est lue par un
  autre.
- La mémoire partagée prend le plus grand maximum accordé, de 1 Gio à
  256 Mio : un téléphone refuse parfois d’en réserver autant.

**Le même arbre que le binaire.** `npm run check:wasm` (`dev/wasm-check.mjs`)
joue un même scénario — roques, mat, pat, promotion, répétition, position
refusée, `perft` — contre le binaire natif et contre les trois modules, et
exige des transcriptions identiques au temps près : nœuds, scores, variantes
et coups. Le module à fils y tourne dans des `worker_threads` de Node
(`dev/wasm-thread-worker.mjs`) ; il doit en plus annoncer les mêmes options
que le binaire, jouer un coup légal à deux et quatre fils, ne rendre aucun
coup pendant un ponder avant `ponderhit`, et s’arrêter sur `stop`. Le
workflow ne publie qu’à ces conditions.

**Moins fort que le moteur installé, et la page le dit** : ni AVX2, ni la
vitesse du natif, et sur le repli un seul cœur. Mesuré le 27 oct. 2026, dans
Node 22 sur le conteneur de session, cinq paires alternées à la profondeur
15 : le binaire de base (sans AVX2) **1,55 M** nœuds/s en médiane, le module
SIMD du repli **0,97 M** (× 0,62, plus lent cinq fois sur cinq), le module
sans SIMD **0,45 M**. Le module à fils, une mesure chacun le 28 oct. :
**1,1 M** à un fil, **2,3 M** à deux et **4,3 M** à quatre, cumulés sur les
fils — des nœuds par seconde, pas une force. Un navigateur et un téléphone ne
sont pas Node sur un serveur : ces chiffres situent les modules entre eux,
pas la vitesse chez l’utilisateur.

**Le ponder du repli, par tranches** (`src/engine/web/webEngine.ts`). Le Worker
unique ne lit aucun message pendant une recherche. `go ponder` y devient une
suite de `go movetime 150` sur la position pariée ; chaque tranche repart de
la profondeur 1 mais retrouve en 0 à 13 ms, par la table, ce que les
précédentes ont établi (mesuré sur deux positions). `ponderhit` attend la fin
de la tranche puis lance la vraie recherche, table chaude ; `stop` attend la
fin de la tranche. Une itération plus longue qu’une tranche ne s’achève
jamais : c’est pourquoi il est moins bon.

Le mode `pages` de Vite (`vite.config.ts`) substitue `src/engine/WebEngine.ts`
à `src/engine/DevelopmentEngine.ts` partout où il est importé : le transport
reste un seul fichier, et `src/engine/transportContract.ts` fait vérifier par
TypeScript que le second offre tout ce qu’exporte le premier. Hors de ce mode,
le build ne contient ni module WebAssembly, ni Worker, ni service worker, et
l’interface est inchangée.

Construire et essayer localement, avec les cibles WebAssembly
(`rustup target add wasm32-wasip1 wasm32-wasip1-threads`) :

```sh
npm --prefix ui run build:pages     # les trois modules (dev/build-wasm.mjs), puis le site
npm --prefix ui run check:wasm      # contre target/release/shallowred
npm --prefix ui run preview:pages   # http://localhost:4173 : le service worker y isole la page
```

## Préparer, jouer, revoir

L’accueil ne montre pas de plateau. Choisir le moteur local, deux joueurs
sur cet appareil ou deux moteurs, puis la cadence. Contre le moteur, choisir Blancs, Noirs ou
Aléatoire. Le tirage au sort se fait une seule fois par nouvelle partie.
Les réglages validés sont mémorisés localement ; valeurs initiales : moteur,
Blancs, 5 minutes + 3 secondes. Tous les anciens préréglages et les cadences
personnalisées (0,5–180 minutes, incrément 0–60 secondes) restent disponibles.

La préparation du moteur est annulable. Une erreur conserve les réglages et
propose une aide pour lancer le pont. Le mode ne change jamais implicitement.

En jeu, le plateau est centré, entouré des joueurs, des pendules et des commandes.
L’historique est fermé par défaut : « Coups » l’ouvre à côté sur grand écran,
ou en dessous sur téléphone. Son bouton « Exporter PGN » télécharge toute la
partie réelle, pendant le jeu ou après la fin, même quand une ancienne position
est sélectionnée. Une partie en cours conserve le résultat `*` ; les noms,
cadences et la position initiale personnalisée sont exportés. Les options regroupent retournement, évaluation,
profondeur et export PGN. Le moteur factice est réservé
aux tests ; les diagnostics UCI ne sont accessibles qu’en développement.

La pendule blanche démarre quand la partie devient jouable, après la connexion
UCI éventuelle. Si le moteur joue les blancs, il commence immédiatement et
son temps de réflexion est compté. Les erreurs et reconnexions suspendent le
décompte ; la reconnexion conserve position, pendules et camp humain.
Le temps est mesuré avec une horloge monotone, indépendant de la fréquence
d’affichage. Une promotion consomme du temps jusqu’au choix de la pièce.

« Abandonner » demande confirmation ; contre le moteur, l’humain abandonne,
et à deux joueurs, le camp au trait. L’abandon ferme la recherche, fige les
pendules et produit un résultat PGN. Quitter la partie via l’accueil ou
« Nouvelle partie » demande aussi confirmation et termine par abandon.
Ouvrir ces confirmations ne met pas le temps en pause.

Après la fin : « Analyser la partie », « Rejouer » avec les mêmes réglages,
ou « Nouvelle partie » pour les modifier. La préparation garde la partie
précédente accessible jusqu’au démarrage réussi de la suivante.

Aucune commande de reprise de coup (annuler/refaire) n’est accessible, contre
le moteur comme à deux joueurs. Les flèches, les touches `←` / `→` ou `<` / `>`
et les coups cliquables de l’historique permettent seulement de relire la partie.
La position réelle et le PGN restent intacts, le moteur et les pendules continuent.
Une position ancienne est en lecture seule : revenir à la partie pour jouer.
Les évaluations et la profondeur du direct sont masquées pendant cette relecture.
La navigation reste sur le coup choisi si le moteur joue entre-temps ; en direct,
elle suit automatiquement les nouveaux coups. Les mêmes raccourcis fonctionnent
dans l’analyse, sauf dans les dialogues et les champs de saisie.

À la fin de la partie, le résultat et les actions « Analyser la partie »,
« Rejouer » et « Nouvelle partie » apparaissent dans un encart sur le plateau.
On peut le masquer pour revoir la position ; le bouton « Résultat » le réaffiche.
Parcourir les coups masque aussi cet encart.

### Plein écran

Sur ordinateur, « Plein écran » dans la barre de la partie met la page en
plein écran, comme F11, et donne au plateau toute la hauteur de l’écran :
joueurs, pendules et commandes passent dans une colonne à sa droite,
l’adversaire en haut et soi en bas, au ras du plateau. Mesuré dans Chromium :
de 472 à 720 pixels de côté à 1366×768, de 744 à 1 032 à 1920×1080, sans
défilement, le panneau des coups compris. Échap ou « Quitter le plein écran »
rendent la mise en page habituelle ; le mode survit aux revanches. Un
navigateur qui refuse le plein écran garde le grand plateau. Le bouton n’est
pas proposé sur un écran tactile, et la page est inchangée hors de ce mode
(`src/boardFocus.ts`, règles `html.board-focus` de `src/index.css`).

### Moteur contre moteur

« Deux moteurs » permet de choisir un moteur UCI pour les Blancs et un autre
pour les Noirs, dans la même liste que l’analyse et les problèmes. On peut
ajouter un binaire via « Ajouter un moteur local », sans redémarrer. Choisir
ShallowRed des deux côtés lance deux processus indépendants. La partie commence
depuis la position classique par défaut, après que **les deux moteurs** ont terminé leur
préparation UCI ; cette préparation ne consomme pas leurs pendules.

Chaque camp possède ses propres options de cœurs et de réflexion pendant le
tour adverse, vérifiées sur le moteur sélectionné et visibles dans sa case.
Valeurs initiales : un cœur et réflexion anticipée désactivée. « modifier », sur
la pendule d’un camp, déséquilibre les pendules. Les réglages sont conservés pour
la prochaine partie et pour « Rejouer ».

Le plateau est en mode spectateur : les moteurs jouent automatiquement et les
coups humains, prémouvements et reprises de coups sont bloqués. L’historique,
les flèches au clavier, les dessins et le retournement restent disponibles.
L’évaluation facultative est celle du moteur au trait, du point de vue des
Blancs ; les deux moteurs peuvent donc avoir des évaluations différentes.
La profondeur peut également être affichée, séparément pour chaque moteur.

« Mettre en pause » fige les pendules et ferme les recherches des deux camps.
« Reprendre le match » reconnecte les moteurs sur la même position et tout son
historique, avec le temps restant. Une panne d’un seul moteur suspend tout le
match ; « Reconnecter » reprend de la même façon. Une recherche interrompue
repart à zéro : sa table de transposition n’est pas conservée lors d’une pause.

« Arrêter le match » demande confirmation et conserve les coups avec le
résultat PGN `*`, sans attribuer de victoire. Mat et nulles suivent les règles
de chess.js ; comme dans les autres modes, un arrêt au temps reste explicitement
« Résultat non arbitré » (`*`), avec `Termination "time forfeit"`.
Le PGN contient les noms UCI des deux joueurs et leurs cadences. Après l’arrêt
ou la fin, la partie peut être exportée et analysée avec le moteur choisi dans
la revue ; les moments clés des deux camps sont pris en compte.
Ce mode est un match ponctuel observable, sans tournoi ni mesure Elo.

## Gestes sur le plateau

Pendant la partie comme en analyse, `←` / `→` et `<` / `>` parcourent les coups.
Ces raccourcis restent actifs quand le plateau ou un bouton a le focus ; ils
ne s’appliquent pas dans un formulaire ou un dialogue. Revoir une position ne
modifie pas la partie et ne suspend pas la pendule.

Contre le bot, sélectionner une pièce et sa destination pendant son tour prépare
un prémouvement. Un seul coup peut être en attente : une nouvelle sélection le
remplace. Il est joué après la réponse du moteur seulement s’il reste légal.
La promotion d’un prémouvement se fait en dame ; les autres promotions restent
accessibles en jouant normalement. Échap, un clic droit, le bouton « Annuler le
prémouvement » ou la navigation dans l’historique annulent le coup prévu.
Reconnexion, nouvelle partie, abandon et fin au temps l’effacent également.

Glisser avec le bouton droit dessine une flèche ; un clic droit sur une case
trace un cercle. Refaire le même dessin l’efface, et un clic gauche efface les
repères. Les dessins fonctionnent en partie, en relecture et en analyse. Ils
sont conservés pendant les mises à jour du moteur, puis effacés au changement
de position. Ils ne changent ni les coups ni le PGN.

## Cadences et options du moteur

L’écran de préparation est à plat : aucun menu à déplier pour la cadence, les
cœurs ou le ponder (Théo, 2 nov. 2026). Sous le mode de jeu viennent les
profils, la cadence, puis deux cases côte à côte — vous et le moteur, ou les
Blancs et les Noirs —, l’une sous l’autre sur téléphone.

**Les profils** pré-remplissent d’un clic la cadence, le ponder, les cœurs et,
face au moteur, les retours en arrière ; on lance ensuite par « Jouer ». Quatre
profils face au moteur, étiquetés de « Facile » à « Abominable », et quatre pour
deux moteurs ; aucun à deux joueurs. Ils ne touchent ni au camp, ni aux moteurs
choisis, ni à la position. Leurs « cœurs conseillés » sont résolus sur la
machine, et la carte affiche le vrai nombre. **Un profil n’est mis en avant
que tant que les réglages sont exactement les siens** : toucher à l’un d’eux
l’éteint, retrouver ses valeurs le rallume (`src/profiles.ts`).

**La cadence** : quatre cadences toutes prêtes et une carte « Personnalisée »
(minutes et incrément), qui règlent les deux camps ensemble. Chaque case affiche
ensuite son temps comme une pendule ; « modifier » le change **pour ce camp
seulement**, à la seconde près — de 30 s à 180 min, jusqu’à 60 s d’incrément —,
Entrée valide et Échap annule. Quand les deux temps diffèrent, « Remettre le
même temps » apparaît dans la seconde case. Ces temps suivent les joueurs, même
avec les Noirs ou un camp aléatoire, et valent aussi à deux joueurs.

**Les retours en arrière** se règlent dans la case de chaque joueur humain.
Pendant la partie, et jamais après sa fin, « ↶ Reprendre mon coup » annule votre
dernier coup face au moteur, et sa réponse s’il l’a jouée — sa recherche et son
ponder sont arrêtés ; à deux joueurs, « ↶ Annuler le dernier coup » annule le
dernier coup joué, si son auteur a droit aux retours. Les coups repris
disparaissent de l’historique et du PGN. **La pendule** (Théo, 2 nov. 2026) :
le temps de celui qui reprend reste dépensé, seuls les incréments de ses coups
repris lui sont retirés — reprendre puis rejouer le même coup ne fait donc rien
gagner ; l’adversaire retrouve sa pendule d’avant sa réponse, le temps qu’il a
réfléchi depuis compris. Si le temps qui reste, incréments retirés, est épuisé,
la pendule tombe (`GameController.takeBack`). **Le moteur n’est pas relancé** :
sa recherche ou son ponder s’arrête et son coup est ignoré, mais il garde sa
session, donc sa table de transposition et ses historiques, comme entre deux coups.
Le relancer à neuf l’aurait fait rejouer à froid, moins profond à temps égal.
Seule exception, la version web de repli à un fil, où arrêter une recherche
remplace le moteur (« Version web ») ; son ponder par tranches, lui, le garde.

**« Modifier la position de départ »**, centré sous les cases, vaut pour les
trois modes. Face au moteur, il propose « Éditer votre camp » et « Éditer le
camp du moteur » (Théo, 2 nov. 2026) : chacun ouvre un échiquier de
préparation — retirer plusieurs pièces, les déplacer en deux clics, ou les
remplacer depuis la palette —, l’autre camp restant visible et verrouillé. Chaque
configuration suit la couleur de son camp, y compris après un tirage aléatoire ;
la position doit donc valoir dans les deux sens. Annuler conserve la
configuration précédente ; Réinitialiser restaure l’armée classique. Un roi par
camp, au plus 16 pièces et 8 pions par camp, aucun pion en dernière rangée, aucun
chevauchement et aucun roi en échec au départ sont requis. Les trois premières
règles sont celles de `cozy-chess`, la bibliothèque de règles de ShallowRed :
au-delà, le moteur refuse la position — vérifié le 3 nov. 2026 —, et
l’interface traite ce refus comme une erreur, au lieu de laisser le moteur
chercher sur la position d’avant. La position et les droits de roque sont
conservés dans le jeu, le ponder, le PGN et l’analyse. Les pièces retirées ne sont pas comptées
comme des captures.

À deux moteurs comme à deux joueurs, le lien propose « Éditer les Blancs » et
« Éditer les Noirs ». Chaque camp se configure séparément sur la position
complète ; les pièces adverses sont verrouillées, même si elles ont été déplacées
dans une configuration précédente. La validation concerne les deux camps
ensemble : aucun chevauchement, un roi par camp, aucune position initiale en
échec ou déjà terminée. Les droits de roque suivent les pièces conservées sur
leurs cases d’origine. La position est mémorisée pour « Rejouer », le PGN et
l’analyse, séparément pour chaque mode ; elle reste indépendante du choix des
moteurs. Une position personnalisée est signalée sous le lien, avec « Revenir
à la position classique ».

La case d’un moteur interroge le moteur connecté et propose les fonctions qu’il
annonce par UCI :

- « Ponder » (« Réfléchit pendant votre tour », ou « pendant le tour adverse »
  entre deux moteurs) active `Ponder`, désactivé par défaut. Après
  son coup, le moteur peut préparer une réponse au coup qu’il anticipe. Si le
  joueur le choisit, `ponderhit` poursuit cette recherche ; sinon, `stop` et
  l’attente de son `bestmove` précèdent la recherche de la position réelle.
  Cette anticipation ne joue aucun coup et ne débite pas la pendule du moteur.
  Abandon, temps écoulé et nouvelle partie l’arrêtent également. L’évaluation
  anticipée n’est pas affichée sur la position réelle.
- « Cœurs de calcul » règle `Threads`, à 1 par défaut. La saisie est bornée par
  les capacités UCI et les cœurs logiques annoncés par le navigateur. Cette
  option sollicite davantage le processeur ; elle s’applique au moteur de jeu.

La connexion de début de partie vérifie de nouveau ces options avant de lancer
les pendules. Un réglage non pris en charge produit une erreur explicite.
Les cadences asymétriques sont exportées avec `TimeControl "?"` et les en-têtes
complémentaires `WhiteTimeControl` / `BlackTimeControl`, en secondes, afin de ne
pas annoncer à tort une cadence commune.

Sous les cœurs, une ligne « Conseil : N cœurs · appliquer » estime le maximum
à utiliser — son explication s’affiche au survol —, à partir des cœurs
**logiques annoncés par le navigateur** et des limites UCI du moteur. Il réserve
un cœur pour l’interface quand c’est possible. Contre un humain, le ponder ne
rajoute pas de moteur concurrent. Entre deux moteurs sans ponder, les recherches
alternent et chacun peut utiliser le même budget. Dès qu’un des deux active le
ponder, le conseil partage le budget et réduit encore sa part si l’autre moteur
est déjà réglé plus haut. Sur un ou deux cœurs, les recherches simultanées et
l’interface doivent partager les ressources.

« appliquer » change le réglage uniquement sur demande. Le conseil
se met à jour avec les options de l’autre camp ; il ne les change pas automatiquement
et ne constitue pas une mesure de performance. Le navigateur ne permet pas de
connaître précisément les cœurs physiques, la charge actuelle ou les limites
d’un conteneur. Le réglage reste manuel, dans les limites proposées par l’UI.

## Analyse et affichage

« Importer un PGN », depuis l’accueil ou la revue, accepte du texte collé ou un
fichier `.pgn`. Le PGN est validé avant de remplacer l’analyse : une seule partie
d’échecs classiques, au moins un coup, au plus 1 Mo et 2 000 demi-coups. La partie
peut être inachevée. Les en-têtes FEN/SetUp sont conservés, et les commentaires
et variantes sont acceptés ; seule la ligne principale est analysée. Les noms
des joueurs apparaissent dans la revue. Les imports restent en mémoire, pas en
stockage permanent. Une erreur conserve le texte saisi et la revue précédente.

« Analyser la partie » ouvre la revue et lance automatiquement la première
analyse à 0,5 seconde par position, avec une connexion moteur indépendante.
La navigation permet de revoir la partie même sans moteur disponible. Les
onglets « Analyse » et « Coups » regroupent les détails et l’historique.
Dans « Coups », « Exporter PGN » télécharge le PGN complet de la partie analysée,
y compris ses en-têtes et ses commentaires d’origine. La sélection d’une position
ou l’exploration d’une variante ne change pas cet export ; les annotations
calculées par l’UI ne sont pas ajoutées au fichier.

Chaque position est envoyée avec son historique complet. Le meilleur coup et
la variante principale sont vérifiés avec chess.js ; cliquer sur un coup de
la variante change uniquement la copie affichée. Le retour à la position de
la partie est explicite. Aucune commande MultiPV n’est utilisée.

Les options proposent 0,25, 0,5, 1 ou 3 secondes par position. Modifier le budget
suggère « Relancer l’analyse » dans la fenêtre des options pour appliquer ce
réglage. Les préférences d’affichage s’appliquent immédiatement sans recalcul.
« Arrêter » ou quitter la revue interrompt
la recherche, en conservant les résultats partiels. Revenir ne relance rien
automatiquement ; les options permettent alors de relancer l’analyse complète.
Pendant le calcul, un indicateur animé, un compteur de positions et un texte
expliquent la progression : évaluations, puis vérification des annotations.
La navigation dans les coups reste disponible.

Les scores sont normalisés du point de vue blanc. La courbe est plafonnée
visuellement à ±5 pions ; les scores absents restent inconnus. Les différences
avant/après sont des estimations dépendantes du temps de recherche, pas des
jugements définitifs ni des probabilités. La perte numérique n’est pas calculée
pour les mats ou les bornes. Les positions terminales connues ne sont pas
recherchées. Pendant une variante, la barre attend le calcul de la position
explorée puis affiche son évaluation propre.

L’évaluation est masquée par défaut en jeu et visible en analyse. Les deux
préférences sont indépendantes. Une ancienne préférence commune est conservée
comme valeur initiale des deux vues. La profondeur pendant le jeu est optionnelle,
masquée par défaut, avec une préférence indépendante mémorisée. Elle reste visible
dans l’analyse. À deux joueurs, aucune fausse évaluation n’est affichée.

## Résoudre un problème

Depuis l’accueil ou la navigation, ouvrez **Problèmes**. Collez une FEN complète
(six champs) ou chargez un fichier `.fen` ou `.pgn`, puis cliquez sur
**Charger la position**. Le plateau affiche le camp au trait avant tout calcul.
Dans un PGN, choisissez la position initiale (par défaut, avant une éventuelle
solution écrite) ou la dernière position. Un PGN contenant uniquement une
position FEN est accepté ; l’import des parties garde son exigence de coups.

Choisissez le moteur d’analyse et un temps maximal de recherche de 1, 3, 10 ou 30
secondes, puis **Résoudre avec le moteur**. Ce budget est un plafond : le moteur
peut s’arrêter dès qu’il trouve un mat (ShallowRed le fait), même si vous avez
choisi 30 secondes. Le score et la profondeur apparaissent
pendant le calcul. À la fin, le premier coup conseillé est indiqué par une
flèche et la suite proposée peut être parcourue avec les boutons, les coups
cliquables et les touches `←` / `→` ou `<` / `>`. L’évaluation affichée concerne
toujours la position analysée, même pendant la lecture de la suite : la position
de départ pour la solution initiale, ou celle après votre réponse pour une variante.

Quand le moteur annonce un mat mais fournit une variante tronquée, l’UI lui
demande de chercher depuis la fin de cette variante, avec le temps restant du
même budget. Ces recherches gardent l’historique et ne remplacent ni le score
ni la profondeur de départ. Elles s’arrêtent au mat, à une nulle, à une annonce
incompatible ou à la fin du budget, sans dépasser la distance de mat annoncée
ni 128 demi-coups. L’écran indique si la suite affichée atteint réellement le
mat ou reste incomplète. Une solution peut différer d’une solution historique :
le moteur choisit une défense et il peut exister plusieurs coups qui matent.

Pour explorer une autre défense, revenez avant un coup du camp adverse avec
les flèches ou les coups cliquables, puis jouez une autre réponse sur le plateau.
**Changer cette réponse**, affiché après une réponse adverse sélectionnée,
revient directement avant ce coup. Le camp du problème est celui qui a le trait
au chargement ; seul le camp opposé est modifiable dans ce parcours. Une promotion
ouvre le choix de la pièce.

Le moteur reconstruit la suite depuis votre nouvelle réponse, avec le budget
sélectionné et ses meilleurs coups proposés pour les deux camps. Les coups
précédents sont conservés ; toute la fin de la suite est remplacée, y compris
les réponses choisies plus tard. Vous pouvez donc modifier successivement
plusieurs réponses adverses. Les coups choisis sont marqués **Votre réponse**
et le score indique la position après la dernière réponse choisie. **Recalculer
cette variante** reprend depuis ce point. **Revenir à la solution** restaure la
suite initiale sans nouveau calcul, en conservant le rang du coup examiné.
Une interruption ou une erreur laisse le préfixe choisi visible et permet de
relancer ; les résultats tardifs ne peuvent pas remplacer une autre suite.

**Arrêter**, quitter l’écran ou remplacer le problème annule la recherche.
Changer de moteur ou de temps efface l’ancienne solution avant le prochain
calcul. Les entrées invalides sont refusées, y compris un roi adverse déjà
attaqué, des droits de roque incohérents ou une prise en passant impossible.
L’historique d’un PGN est conservé pour la dernière position (répétitions
comprises). Une position déjà terminée ne lance pas le moteur.

Limites : une position à la fois, jusqu’à 1 Mo et 2 000 demi-coups pour un PGN.
Les collections CSV/EPD et les variantes autres que les échecs classiques ne
sont pas prises en charge. « Mat en N » rapporte ce qu’annonce le moteur au
temps choisi ; sans annonce de mat, l’UI présente sa recommandation. La variante
peut rester incomplète si le temps manque ou si le moteur ne confirme pas son
annonce. Même menée jusqu’au mat, elle n’est pas une preuve couvrant toutes les
défenses : l’UI ne construit pas un arbre exhaustif de résolution.

## Analyse interactive

Un seul écran réunit revue, exercices et variantes. Les flèches `←` / `→`,
`<` / `>` parcourent chaque coup. « Prochain moment clé » déroule la partie
jusqu’au prochain coup notable du camp humain contre le bot, des deux camps
à deux joueurs. Pour un PGN importé, les deux camps sont retenus par défaut ;
« Options d’analyse » permet de choisir son camp. Les coups adverses restent
accessibles individuellement et peuvent toujours être retentés.

Jouer directement sur le plateau ouvre une variante, sans changer de mode.
Les deux camps sont jouables ; les flèches remontent la variante et permettent
de créer d’autres branches. « Revenir à la partie » retrouve le coup sélectionné.
Les variantes restent accessibles depuis leur point de départ, en mémoire,
sans modifier le PGN original.

Pendant l’exploration, « Meilleur coup dans cette position » conseille le camp
au trait après votre coup hypothétique. « Montrer le coup » affiche une flèche
sur le plateau ; « Jouer ce coup » poursuit la variante, promotions comprises.
La recommandation attend la fin du calcul et reste masquée pendant une retentative
sans solution. Un changement de moteur ou une relance invalide ces conseils.
Le panneau « Détails et meilleure suite » conserve la recommandation avant le
coup étudié, pour comparer ce choix à celui qui a été joué.

« Réessayer ce coup » revient avant le coup visible et masque solution et
évaluation jusqu’à la tentative. Il est mis en avant après une erreur du camp
choisi. Après la tentative, on peut continuer à jouer, retenter ou consulter
la solution. Les badges sont affichés sur le plateau et dans le panneau,
avec les mêmes règles que pour les coups de la partie.

L’évaluation utilise le moteur sélectionné et l’historique UCI complet,
répétitions comprises. Chaque nouvelle position est calculée à 1,5 seconde,
puis comparée à la position avant le coup. Les cas sensibles ou contradictoires
sont vérifiés à 3 secondes par position, notamment avant d’attribuer « Brillant ».
Les badges restent provisoires pendant ce calcul. Une incohérence persistante
reste signalée plutôt que de recevoir une classification arbitraire.
Les recherches abandonnées sont annulées ; leurs réponses tardives sont ignorées.
Les résultats sont conservés par branche et invalidés à la relance de l’analyse.

## Comprendre un coup

L’analyse pédagogique explique **certaines conséquences tactiques courtes** :
perte ou gain de matériel, reprises et mats courts. Elle utilise les variantes
et évaluations du moteur choisi, puis vérifie le motif et le bilan après reprises.
Le classement d’un coup et l’explication de sa raison sont deux résultats distincts.
Un coup peut être classé sans que sa cause soit suffisamment confirmée.

« Montrer pourquoi » ouvre uniquement la conséquence acceptée, sur le même
échiquier. La première position est déjà après le coup examiné. Les flèches,
`←` / `→` et `<` / `>` parcourent les étapes ; « Retour au coup examiné » restaure
la partie ou la variante et ses dessins. Les variantes brutes restent séparées,
dans « Variantes du moteur », repliées par défaut. Elles ne constituent pas à
elles seules une explication du coup. Une démonstration ne modifie pas le PGN.

Une reprise est replacée dans l’échange déjà commencé : le bilan depuis la reprise
et celui de l’échange entier peuvent différer. Une capture compensée n’est pas
présentée comme un nouveau gain. Une promotion est comptée avant la capture
éventuelle de la pièce promue. Quand une suite est incomplète, le bilan garde
son incertitude.

Les explications négatives couvrent notamment la double attaque, le clouage
absolu exploité, la retraite fermée, la défense retirée, la ligne ouverte,
le défenseur détourné, la menace ignorée et la pièce déplacée puis capturée.
Les occasions favorables vérifiées couvrent les fourchettes, les clouages et
le défenseur échangé. Cette liste décrit les mécanismes disponibles, pas une
promesse de reconnaître tous les coups de ces catégories.

Le calcul concerne seulement le coup consulté, avec progression, cache,
annulation et un délai partagé de 12 secondes. Les vérifications utilisent deux
budgets, 300 et 900 ms. Naviguer, masquer les annotations ou ouvrir un retry
sans solution arrête le calcul. Les réponses tardives ne sont pas affichées.
Les repères restent masqués quand les annotations le sont ou que la solution
d’un exercice n’a pas été révélée. La barre ne réutilise pas le score du coup
étudié sur une position différente de la démonstration.

**Limites :** les plans, les compensations positionnelles et les combinaisons
longues ne sont pas expliqués de façon fiable. Une seule continuation ne prouve
pas que toutes les réponses sont forcées ; une seule alternative ne prouve ni
le meilleur coup global ni son unicité. Les preuves de mat court ont leur contrôle
spécifique. Plus de temps peut stabiliser une évaluation sans fournir la raison
manquante. Une cause non confirmée reste explicitement inconnue ; une observation
sur le centre ou le développement ne la remplace pas.

Le périmètre livré et ses limites sont décrits dans
[ANALYSE_PEDAGOGIQUE.md](ANALYSE_PEDAGOGIQUE.md). La
[backlog](BACKLOG_ANALYSE_PEDAGOGIQUE.md) conserve uniquement les points de clôture,
et la [relecture finale](RELECTURE_ANALYSE.md) fixe six cas, dont les deux premiers
textes ont déjà été relus. Les instantanés de développement et les mesures ne
constituent pas une validation pédagogique générale.

### Indices et approfondissement à la demande

Pendant « Réessayer », « Un indice » donne une idée générale sans nommer de case
ni dévoiler le coup. « Quelle pièce ? » nomme et encercle uniquement la pièce à
jouer. La destination, les variantes, le verdict et l’évaluation restent masqués.
« Voir la solution » joue le coup explicitement demandé. Le plan d’indices est
conservé pendant l’exercice ; retenter ou changer de moteur réinitialise son
niveau. Les repères suivent le retournement du plateau et disparaissent dès que
l’on joue ou quitte l’exercice. Ces aides demandées restent accessibles même
si les annotations automatiques sont masquées.

Les indices s’appuient sur une PV légale associée au meilleur coup et à un score
exact. Sans motif confirmé, ils donnent un conseil général. « Préciser cet indice »
propose alors une recherche ciblée ; un indice indisponible peut aussi être vérifié
sur demande. La solution n’est jamais affichée à la fin de ce calcul sauf si
l’utilisateur a expressément demandé « Voir la solution ».

Sur un coup sans explication concrète ou non classé, « Approfondir ce coup »
recalcule les positions avant et après. Chaque recherche dispose de 3 secondes,
avec un délai total de 10 secondes, connexion comprise. L’état du calcul et un
bouton d’arrêt sont visibles ; le plateau et la navigation restent utilisables.
La navigation, la fermeture ou le changement de moteur annulent la demande.
La paire de résultats n’est appliquée qu’une fois complète, à la courbe, aux
scores et au verdict de la partie ou de la variante concernée.

Le cache distingue la revue, sa révision, le moteur et l’historique UCI complet,
pas seulement la FEN. Un résultat déjà vérifié sert aussi aux indices suivants.
Les recherches supplémentaires attendent la fin de l’analyse principale ou de
la variante ; elles ne sont jamais lancées en boucle. Les caches sont bornés
à 64 demandes et 128 positions par revue. Les résultats tardifs sont ignorés.
Une vérification ne garantit pas une meilleure explication : si elle reste
incomplète ou contradictoire, l’interface le dit et conserve le verdict inconnu.
Relancer l’analyse depuis les options renouvelle les caches.

### Repères positionnels

Le volet replié « Observations complémentaires » décrit des changements vérifiés
sur le plateau. Il vient après l’explication et ses actions, même quand aucune
cause du verdict n’est identifiée ; il ne remplace jamais cette explication. Une seule
observation principale est retenue :

- Premier développement d’un fou ou cavalier, si l’historique depuis la position
  standard le prouve et que l’on est dans les quinze premiers coups.
- Tour placée sur une colonne ouverte ou semi-ouverte ; une colonne ouverte n’a
  aucun pion, mais elle peut encore contenir d’autres pièces.
- Pions nouvellement doublés, isolés ou passés, pour l’un ou l’autre camp.
- Déplacement du roi et de la tour au roque, ou diminution des pions proches
  devant un roi sur une aile en présence d’une dame adverse.
- Mobilité légale accrue d’une pièce, accès à plusieurs cases centrales ou
  occupation du centre par un pion.

« Voir les cases concernées » affiche directement les cercles bleus après le
coup, sans revenir avant ni ouvrir une démonstration à parcourir. Aucun bouton
n’est proposé pour un simple développement ou une observation qui ne fait que
montrer une case déjà visible. Toutes les nouvelles destinations d’un repère de
mobilité sont montrées. Le panneau d’analyse et le coup étudié restent en place.
« Masquer les repères » retrouve les dessins personnels ; les flèches/clavier
continuent de parcourir la partie (ou la variante en cours).
« Comparer avec le coup proposé » reste facultatif et utilise le même point de
départ. Scores exacts, verdict exploitable et suites légales sont requis. Les
repères de l’alternative montrent directement sa position après le coup, clairement
étiquetée. Le score du coup joué n’est pas réutilisé sur cette autre position.
Les repères respectent l’orientation, les variantes, la préférence d’annotations
et le retry caché. Ils ne créent aucune branche utilisateur.

Ces observations **ne prouvent pas la cause du verdict moteur** : le développement
peut laisser une pièce en prise, des pions doublés peuvent être compensés, un roi
roqué peut subir une attaque et un pion passé peut être bloqué. La mobilité est
comptée sans prise, comme si le même camp rejouait, avec les règles de légalité ;
les cases montrées ne sont pas promises sûres après la réponse adverse. Ce calcul
est omis pendant un échec. La couverture du roi compte seulement ses pions amis
sur trois colonnes et les deux rangées devant lui ; ce n’est pas une évaluation
globale de sa sécurité.

Les détecteurs comparent le coup joué à la position précédente. Ils ne répètent
pas une propriété inchangée et ne remplissent pas systématiquement le panneau.
L’historique d’une pièce n’est pas deviné à partir d’une FEN personnalisée. Une
observation n’ajoute aucune recherche moteur ; les calculs locaux sont conservés
dans un cache borné à 128 situations, avec leur historique. L’approfondissement
facultatif reste disponible lorsqu’une cause précise manque, sans garantie
d’en trouver une.

Le [périmètre livré et ses limites](ANALYSE_PEDAGOGIQUE.md) décrit ce que l’on peut
attendre de cette fonctionnalité. La [backlog de clôture](BACKLOG_ANALYSE_PEDAGOGIQUE.md)
ne prévoit plus d’extension automatique.

## Annotations de la revue

Les annotations sont visibles par défaut et désactivables dans « Options
d’analyse », indépendamment de la barre et de la courbe. Ce choix est mémorisé.
Le badge sur le plateau, l’historique et le panneau « Coup joué » qualifient
tous le coup qui a conduit à la position sélectionnée. Les scores avant/après,
la profondeur et la meilleure suite se rapportent à ce même coup. La variante
recommandée part de la position avant ce coup ; la barre et la courbe montrent
la position après ce coup. À la position initiale, seul le score courant est
affiché. Les variantes ne portent pas le badge de la partie.
Les annotations ne sont pas exportées dans le PGN.

Les onze repères sont : `!!` brillant, `!` coup décisif, `★` meilleur coup,
pouce blanc vectoriel pour excellent, `✓` bon coup, `?!` imprécision, `?` erreur,
`??` gaffe, `X` occasion manquée, flèche pour coup forcé et livre pour coup
théorique. Les pictogrammes SVG sont dessinés dans l’interface, sans reprendre
les fichiers de Chess.com.

Le badge du plateau mesure 44 % d’une case (minimum 20 px, maximum 28 px).
Son centre est ancré à 5 % ou 95 % de chaque axe de la case. Les quatre coins
possibles ont donc exactement les mêmes décalages ; le coin est choisi selon
les bords du plateau et les pièces voisines, avec préférence aux coins supérieurs.
Les coordonnées portent sur la surface jouable, sans inclure le cadre.

La classification s’inspire des [catégories publiques de Chess.com](https://support.chess.com/en/articles/8572705-how-are-moves-classified-what-is-a-blunder-or-brilliant-etc).
Elle ne reproduit pas leur modèle propriétaire d’Expected Points. Notre indice
heuristique vaut `1 / (1 + exp(-cp / 400))`, avec les centipions du point de vue
du joueur. La constante 400 est un choix de cette interface, sans calibration
statistique ni ajustement selon l’Elo. Cet indice n’est pas une probabilité.

La perte est `max(0, indice avant - indice après)` : excellent sous 0,02 ;
bon de 0,02 à moins de 0,05 ; imprécision `?!` de 0,05 à moins de 0,10 ;
erreur `?` de 0,10 à moins de 0,20 ; gaffe `??` à partir de 0,20.
« Meilleur coup » exige le premier choix du moteur et une perte sous 0,02.
Chess.com décrit [trois principes pour `!`](https://www.chess.com/article/view/how-to-play-a-brilliant-move) : trouver le seul bon coup,
exploiter une erreur pour passer de l’égalité à une position gagnante, ou
exploiter une erreur pour sauver une position perdante. Notre approximation
couvre les deux changements de résultat ; le seul premier choix UCI ne permet
pas d’affirmer qu’il était l’unique bon coup parmi toutes les alternatives.

« Coup décisif » `!` peut récompenser une occasion gagnante saisie : le coup
adverse précédent fait passer notre indice de moins de 0,80 à au moins 0,80,
avec un gain d’au moins 0,10 ; notre coup est le premier choix du moteur,
conserve un indice d’au moins 0,80 et perd moins de 0,02. Il peut aussi
récompenser un sauvetage : indice au plus 0,20 avant l’erreur adverse, au moins
0,45 après cette erreur et après notre réponse, gain d’au moins 0,10, premier
choix du moteur et perte sous 0,02. Ces deux cas exigent une seconde passe sur
les deux positions. Nous ne testons pas encore le cas de l’unique bon coup.
Un mat forcé vaut 1 pour le gagnant et 0 pour le perdant, indépendamment de sa
distance. Les scores inconnus ou bornés ne produisent pas de jugement moteur
(les faits « forcé » et « théorique » restent disponibles).
Une amélioration supérieure à 0,10 entre deux recherches, ou une perte d’au
moins 0,02 pour le premier choix du moteur, signale une incohérence : le coup
reste non classé, même après confirmation.
Le panneau explique le motif : calcul encore en attente, analyse interrompue,
score absent ou borné, ou incohérence entre les recherches avant/après le coup.
Si le moteur termine sur une borne après avoir déjà fourni un score exact pour
le même meilleur coup pendant cette recherche, la dernière itération exacte
est conservée avec sa profondeur réelle. Un score exact pour un autre coup
ou une autre recherche n’est jamais réutilisé.
Après la vérification habituelle, les coups encore non classés déclenchent deux
passes supplémentaires ciblées sur leurs positions avant et après : budgets
`min(12000, max(3000, 4 × budget))`, puis `min(12000, max(6000, 8 × budget))` ms.
Chaque position n’est recherchée qu’une fois par passe ; la liste est recalculée
entre les passes pour arrêter dès que possible. Les positions terminales sont
exclues. L’arrêt conserve les résultats acquis, et la progression indique cet
approfondissement. Plus de temps peut lever une incohérence mais ne garantit
pas une classification : le nombre de coups restants est indiqué à la fin.

« Occasion manquée » exige que le coup adverse précédent fasse passer notre
indice de moins de 0,80 à au moins 0,80, avec un gain d’au moins 0,10, puis que
notre coup le ramène à 0,55 ou moins. « Brillant » `!!` exige un indice initial
entre 0,50 inclus et 0,80 exclu, final au moins 0,50, une perte sous 0,02 et un
sacrifice de pièce confirmé : la meilleure défense dans la variante du moteur
capture la pièce déplacée, laissant au moins deux pions de matériel en moins
par rapport à avant le coup, encore après notre réponse immédiate. Les pions,
promotions, sacrifices refusés et sacrifices d’une autre pièce ne sont pas
détectés. Ce critère prudent est une approximation, pas un jugement esthétique.

Une seconde passe vérifie les variations d’indice d’au moins 0,10, les premiers
choix incohérents, les mats, les coups décisifs et les sacrifices candidats. Elle revoit les deux
positions et la précédente (pour les occasions manquées), une seule fois par
position, à `min(6000, max(1000, 2 × budget))` millisecondes. Les positions
terminales ne sont pas recherchées. « Brillant » et « Coup décisif » nécessitent la confirmation des
deux positions concernées. La progression indique cette phase ; elle est
interrompable. Les annotations restent marquées provisoires si l’analyse est
en cours, interrompue ou en erreur. Une profondeur plus élevée peut les changer.

### Coups forcés et bibliothèque d’ouvertures

« Forcé » exige exactement un coup légal, calculé par chess.js, y compris les
choix distincts de promotion. Un seul bon coup parmi plusieurs coups légaux
n’est pas un coup forcé. Le badge ne demande aucune évaluation du moteur.

« Théorique » utilise un instantané du [catalogue Lichess](https://github.com/lichess-org/chess-openings)
sous CC0, conservé dans `data/openings/` avec licence et révision dans
`source.json`. L’index généré contient 3 810 lignes, 5 478 positions et 8 058
coups distincts, limités aux 40 premiers demi-coups. Ce sont des lignes nommées,
pas une garantie de force ni un catalogue exhaustif de la théorie. L’index
compare la position et le coup exact, conserve roques et prise en passant,
ignore les compteurs et reconnaît ainsi les transpositions. La détection
s’arrête après le 20e coup de la partie.

Régénérer sans réseau : `node dev/build-opening-book.mjs`. La bibliothèque est
chargée avec la revue, pas à l’ouverture de la page de jeu. Aucune partie n’est
envoyée à un service tiers. « Forcé » a priorité sur les jugements ; « théorique »
remplace les catégories best/excellent/good (ou l’absence de score), mais ne
masque ni imprécision, ni erreur, ni annotation spéciale. Ces deux faits ne
portent pas la mention « provisoire ».

## Limites

Les parties et analyses restent en mémoire ; les préférences seules sont
persistées. Exporter PGN permet de conserver les coups, la cadence, les joueurs
et le résultat. La notation PGN reste anglaise, l’historique affiché français.
Une protection native du navigateur prévient avant de recharger une partie
active. La sauvegarde automatique et les niveaux de difficulté restent à développer.

Au temps, la partie s’arrête et le camp concerné est indiqué. Le résultat PGN
reste `*`, avec `Termination "time forfeit"` et commentaire : les exceptions
liées au matériel restant ne sont pas encore arbitrées. Le moteur n’est pas
modifié par cette interface.

## Vérifications

```sh
npm run lint
npm run typecheck
npm run test:unit
npm run build
CHESS_ENGINE_BINARY=../target/release/shallowred npm test
CHESS_ENGINE_BINARY=../target/release/shallowred CHESS_STOCKFISH_BINARY=/usr/games/stockfish npm test
```

Les tests couvrent règles, promotions, pendules, scores, transport UCI,
annuler/refaire, choix du camp, abonnement/désabonnement, abandon, connexion
tardive, reconnexion, export et analyse. Les tests de pont ouvrent des ports
locaux. Les tests avec le vrai moteur sont ignorés sans `CHESS_ENGINE_BINARY`.

`src/GameMatch.test.ts` couvre le match automatique : préparation des deux
moteurs, pendules asymétriques, historique UCI, options distinctes, pause/reprise,
arrêt, mat/nulle, erreurs, connexions tardives, temps écoulé et ponder.
`dev/match.test.mjs` vérifie deux vrais processus ShallowRed jusqu’au mat, puis
ShallowRed contre Stockfish avec ponder, pause/reprise, noms et export PGN.
Ce second scénario nécessite aussi `CHESS_STOCKFISH_BINARY`.

Avec `npm run dev -- --engines dev/engines.example.json` lancé depuis `ui/`,
un moteur `stockfish` est configuré
sur cette installation ; le parcours Chromium se vérifie ainsi :

```sh
CHESS_BROWSER_BINARY=/chemin/vers/chromium node dev/browser-check.mjs
```

`dev/browser-check.mjs` utilise un profil temporaire et ferme son navigateur
à la fin. Il vérifie préparation, partie à deux, moteur blanc/humain noir,
abandon, protection de navigation, analyse automatique, variantes, préférences
indépendantes, import PGN par texte/fichier/FEN, sélection et ajout de moteurs, exercices, branches alternatives, sous-promotion et parcours mobile. Captures dans `/tmp/chess-ui-visual-check`
ou `CHESS_SCREENSHOTS`. Il utilise `ws` et le protocole de débogage Chromium,
sans dépendance supplémentaire, et nécessite l’accès aux ports locaux.

La galerie de contrôle `/dev/annotations.html` utilise les vrais composants
avec des annotations simulées. Pour ne vérifier que les pictogrammes et leurs
ancrages : `CHESS_ANNOTATIONS_ONLY=1 CHESS_BROWSER_BINARY=/chemin/vers/chromium node dev/browser-check.mjs`.

Le scénario `/dev/explanations.html` utilise des suites déterministes pour
contrôler les explications, le retour au coup examiné, la conservation des
dessins, les variantes et le retry caché sur bureau et mobile. Il couvre aussi
les indices progressifs, leur orientation, leur remise à zéro, les recherches
ciblées réelles, leur arrêt et leur réutilisation. Les cas `?case=uncertain` et
`?case=quiet` complètent les fixtures tactiques pour ces calculs. Les scénarios
`?case=position-development`, `position-file`, `position-castle`, `position-shield`,
`position-pawns`, `position-passed`, `position-activity` et `position-center` couvrent
les observations et leur comparaison, y compris dans une variante utilisateur :
`CHESS_EXPLANATIONS_ONLY=1 CHESS_BROWSER_BINARY=/chemin/vers/chromium node dev/browser-check.mjs`.

Pour vérifier les déplacements après un décalage du plateau (clics, glisser-déposer
et tactile, y compris en échec), ainsi que l'absence de chevauchement des commandes
aux différentes tailles de fenêtre :
`CHESS_PLAY_ONLY=1 CHESS_BROWSER_BINARY=/chemin/vers/chromium node dev/browser-check.mjs`.

Le workflow dédié [UI](../.github/workflows/ui.yml) exécute lint, TypeScript,
tests unitaires et build, puis les tests du pont avec ShallowRed compilé depuis
le dépôt et Stockfish. Il utilise Node.js 22 et `npm ci`. Il se déclenche sur
les PR et les push sur `main` qui modifient `ui/**` ou le workflow lui-même,
et peut aussi être lancé manuellement. Le parcours Chromium reste une
vérification locale. La CI du moteur reste indépendante.

## Dépendances et licence

Chessground est publié sous `@lichess-org/chessground` (GPL-3.0-or-later),
chess.js sous BSD-2-Clause. Les pièces sont incluses localement. L’ensemble
du code du dépôt est sous AGPL-3.0-or-later. Les données d’ouvertures Lichess
conservent leur licence CC0-1.0, incluse dans `data/openings/COPYING.txt`.

## Scores et prises

La barre d’évaluation affiche le score en pions (`+1,25` favorise les Blancs,
`−1,25` les Noirs), ou `M3` pour un mat annoncé en trois coups. Le chiffre se
place du côté du camp favorisé et suit le retournement du plateau. `Mat`
signale le mat atteint ; `?` une évaluation indisponible. Les bornes restent
indiquées, avec le détail dans l’infobulle. L’affichage reste optionnel.

Les pièces capturées sont regroupées par type, auprès du joueur qui les a prises.
Le `+N` indique l’avantage de matériel restant sur le plateau : pion 1,
cavalier/fou 3, tour 5, dame 9. Aucun chiffre en cas d’égalité. Une promotion en
dame ajoute donc 8 points nets (9 − 1), puis la capture de cette dame enlève 9.
Le calcul suit la position affichée, y compris en relecture, variante, retentative
ou depuis une FEN avec handicap. Il est indépendant de l’évaluation du moteur.
Les miniatures représentent uniquement les captures connues : ni une promotion
ni une pièce absente au départ ne sont présentées comme une prise.

La ligne des captures conserve sa hauteur avant la première prise, afin de garder le plateau et les commandes à la même place.
