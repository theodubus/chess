---
name: rendre-un-verdict
description: Relever les jobs d'un match de mesure entre deux commits du moteur (match.yml) et en rendre le verdict, dans l'ordre qui ne laisse rien passer, puis fusionner ou non le candidat et inscrire le verdict. À utiliser quand les jobs d'un tel match sont finis, avant d'en dire le moindre chiffre. Pour un réseau candidat aussi, que le skill embarquer-un-reseau y conduit et dont il dit la suite.
---

# Rendre le verdict d'un match

Un verdict se rend sur un critère écrit **avant** de lancer, et dans cet
ordre : chaque étape peut invalider la suivante. Les règles qui le
fondent sont dans `AGENTS.md` (« Ce qui compte comme preuve », « Pièges de
mesure ») ; ce skill en est la procédure, celle des relèves de septembre
à novembre 2026, dont le journal garde les récits.

## 1. Lire chaque job avant de les réunir

- **Son étalonnage**, en tête du résumé de `match.yml` : nœuds par
  seconde et profondeur atteinte en 250 ms. Deux runners peuvent différer
  de plus de moitié ; un verdict reste valide en interne, mais deux runs ne
  se comparent pas sans regarder leurs étalonnages.
- **Ses anomalies**, recensées en fin de journal par `match.yml` : pertes
  au temps, coups illégaux, moteur perdu, nulles par déconnexion ou par
  blocage. **Le verdict ne vaut rien tant que ce nombre n'est pas zéro** :
  une anomalie s'explique et se corrige avant toute lecture de l'Elo.
- **Ses avertissements, par moteur** : un avertissement d'arbitre est une
  mesure, il se relève comme un score. Un correctif doit faire disparaître
  les siens chez le candidat et les laisser chez la référence. cutechess,
  qui joue le ponder et les sondes, n'en émet pas : là, leur absence ne dit
  rien.
- **Son score final** : la dernière ligne `Ptnml`, jamais la première ;
  l'arbitre imprime un score courant après chaque partie.

## 2. Réunir, puis appliquer le critère

- Plusieurs jobs à longueur fixe se réunissent par
  `tools/mettre-en-commun.sh`, qui refuse des matchs qui se contredisent ;
  jamais plusieurs SPRT lus au premier qui franchit sa borne. **Le critère
  se juge sur sa ligne « A LIRE »**, qui compte l'écart propre à chaque
  job (ADR-0051, F-0022) ; le verdict donne les deux intervalles.
- **Un match en deux temps** (ADR-0054) se lit par la même commande, les
  jobs dans l'ordre de leur lancement :

```sh
tools/mettre-en-commun.sh --abandon <les six premiers jobs>
tools/mettre-en-commun.sh --regard 1 <les douze jobs>
tools/mettre-en-commun.sh --regard 2 <les vingt-quatre jobs>
```

  Sa ligne « REGARD » rend la décision, qui s'applique telle quelle :
  adoptée, abandonnée, ou à prolonger — douze jobs de plus aux mêmes
  commits, graines neuves, en tête de la file, sans rien lire avant le
  dernier. Le verdict dit à quel regard il est tombé.
- **Un groupe non homogène** : son amplitude n'est plus un nombre, et le
  critère se lit job par job autant que sur l'ensemble — il tient si
  l'ensemble le passe et qu'aucun job ne le contredit, un job contredisant
  un gain quand sa borne haute est sous zéro (une régression, quand sa
  borne basse est au-dessus). L'écart se cherche
  (le runner, son étalonnage) et se dit inexpliqué s'il l'est. **Un job ne
  se retire jamais après avoir vu son score** ; un groupe trop serré se
  contrôle aussi, graines et vecteurs distincts. Sous un seul effet, un
  groupe sur vingt-deux serait refusé ; dans les faits un sur neuf, chaque
  job portant son écart propre (F-0022).
- **Un job perdu** (runner perdu, sans résumé) se relance à la même graine
  si le plan en écrivait N, rien n'en ayant été compté ; avant, calculer
  si ce qui manque peut encore changer la décision, et le dire.
- Le critère écrit avant s'applique tel quel, **sans le déplacer après
  avoir vu le chiffre**. Un SPRT expiré n'est ni un verdict ni à
  reprendre : il dimensionne le match suivant.
- **Un match à longueur fixe coupé par le plafond** reste lisible sur
  l'effectif joué : l'arrêt dépend de l'horloge, pas des résultats, et
  l'estimateur n'est pas biaisé. Un SPRT coupé, non : sa règle d'arrêt
  dépend des données, il ne se prolonge ni ne se tronque.
- Le verdict se dit avec son effectif, ses bornes et **sa cadence**, et
  contre quelle base.
- **Deux candidats mesurés contre la même base** ne se départagent pas par
  la différence de leurs écarts, ni par une chaîne de matchs : leur match
  direct, apparié, fait foi, et celui qui n'est pas en tête au point doit y
  démontrer pour passer devant. Trois matchs qui bouclent un triangle se
  contrôlent : leur somme orientée tombe à zéro, à l'incertitude composée
  près.
- Contrôler la vraisemblance avant de l'inscrire : un rapport rond, nul ou
  démesuré dit un protocole cassé.

## 3. Si le critère autorise la fusion

Le candidat a été mesuré sur un commit révoqué aussitôt, fusionné en
`merge` pour que son SHA reste atteignable.

- **Un gros changement passe d'abord à cadence longue** (ADR-0055) : à +5 ou
  plus à `8+0,08`, ou si son arbre change de sens entre les profondeurs 12
  et 16, huit jobs à `60+0,6` avant d'entrer ; il entre, sauf borne haute
  sous zéro, et se dose alors selon la profondeur au lieu d'être jeté. Les
  petits se contrôlent en groupe, à +10 cumulés, sur seize jobs.
- **Plusieurs gagnants contre la même base** ne s'additionnent pas sur le
  papier : ils se remesurent ensemble, par une composition, avant
  d'entrer ; sa procédure est celle du skill `passer-a-l-ecran`.
- **Un conflit** avec ce qui a fusionné entre-temps ne se résout pas en
  gardant tout par défaut : si les deux changements touchent la même
  décision de recherche, leur somme n'a jamais été mesurée, et elle se
  mesure avant d'entrer.

**Un `θ` de SPSA** (ADR-0043) n'a ni commit révoqué ni rustine : le
même commit des deux côtés, les réglages du seul candidat dans le nom du
run et son résumé. Ce qui en tient lieu :
- **au lieu de révoquer la révocation**, écrire le `θ` dans les défauts
  des `reglage!` d'`engine/src/search.rs`, sur la base du moment ; si
  `engine/` a changé depuis le commit mesuré, la somme n'a jamais été
  mesurée (plus haut, « Un conflit ») ;
- **les tests qui figent les défauts** tombent avec lui, ceux du moteur
  comme celui du pilote (`tools/src/bin/spsa.rs`), et la référence du
  banc à la profondeur 6 : leurs valeurs attendues ne changent qu'avec
  une demande validée (politique d'autonomie, point 2), posée au verdict
  avec chaque valeur relevée dans une copie jetable ; un test qui
  assertait un sens reçoit l'une des deux réponses honnêtes
  d'`AGENTS.md`, une mesure indépendante à l'appui. Le `θ` entre une
  fois la demande tranchée, en un commit, par les étapes 2 à 6
  ci-dessous ;
- **au registre de l'attic**, aucune ligne : le `θ` vit en entier au
  journal du verdict, ses `SR_<NOM>=<valeur>` et le SHA de la base, de
  quoi rebâtir le même binaire.

Puis, dans l'ordre :

1. Révoquer la révocation, sur la base du moment ; pour un `θ`, écrire
   ses défauts (plus haut).
2. Si l'arbre change, recopier la nouvelle référence du banc là où
   `engine/tests/bench_reference.rs` la vérifie ; le message d'échec du
   test nomme chaque fichier.
3. La table de l'attic (`tools/attic/README.md`) **avant** de vérifier :
   une rustine dont le code vient d'entrer cesse de s'appliquer, et
   d'autres du même voisinage avec elle ; chaque ligne qui bascule passe à
   « non », avec sa raison. `engine/tests/rustines_attic.rs` le juge.
4. `tools/verify.sh` en entier, son code de sortie lu dans un fichier,
   jamais à travers un tube : il lance aussi le test des rustines.
5. Pull request, fusionnée à CI verte par la méthode « merge ».
6. Un balayage de mutation : `workflow_dispatch` de `mutation.yml`, qui
   balaie chaque fichier de sa matrice sur la tête de `main` (l'entrée
   `commit` balaie un candidat sans ouvrir d'issue). Écrire avant ce qu'il
   devrait rendre ; un changement d'arbre déplace le plafond, jusque dans
   des fichiers qu'il ne touche pas. Un verdict rouge se traite selon
   ADR-0035 : corriger ce qui touche aux règles du jeu et aux invariants,
   noter le reste au plafond, avec sa raison.

## 4. Inscrire le verdict, fusionné ou non

- Au journal, une entrée datée : le critère, les jobs avec leurs runs, le
  verdict avec effectif, bornes et cadence, le livre par son fichier et le
  commit qui l'a tiré (il ne se régénère qu'à ce commit, et la graine du
  match ne fait que le permuter), et ce qu'il décide.
- Son `[[match]]` se retire de `tools/file-des-matchs.toml`.
- Un réglage mesuré met à jour sa ligne des réglages ouverts (F-0009,
  F-0010), ou en ouvre une : sa valeur, la mesure qui la borne, sa marge,
  son prochain test. Aucun réglage n'est résolu (ADR-0032).
- **Une technique qui perd ici et qu'un moteur plus fort joue** ne se ferme
  pas avant d'avoir lu comment elle y gagne (ADR-0060) : son commit, son test,
  ce qui la distingue de la nôtre. La différence devient un candidat, ou la
  raison de ne pas l'essayer s'écrit.
- Le sujet du backlog qui portait la mesure se clôt avec cette entrée pour
  référence, ou attend le match suivant que le verdict dimensionne.
- **La ligne du candidat au registre de `tools/attic/`** reçoit son
  verdict, fusionné ou non (un `θ` de SPSA n'en a pas, plus haut) : sa
  rustine y est déposée dès sa création
  (skill `passer-a-l-ecran`), avec celle de chaque sonde. Un candidat de
  retrait rejeté ne s'y dépose pas, son code étant resté dans `main` ; sa
  ligne de verdict porte alors la référence, le candidat et les nœuds du
  banc, de quoi rebâtir le même binaire. Un retrait non tranché s'y dépose.
