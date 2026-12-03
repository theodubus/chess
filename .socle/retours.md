# Retours de chess sur le socle

Les constats de l'agent sur le socle, tenus à jour au fil des sessions
(C-0010). Théo en demande le contenu quand il met le socle à jour, et le
transmet tel quel. Un retour bloquant, ou assez gênant pour demander une
mise à jour urgente, ne passe pas par ici : il se donne aussitôt à Théo,
en prompt. Un constat transmis passe à « Transmis », avec la version du
socle qui le corrige quand elle arrive.

## À transmettre

Version du socle en place : 0.2.0. Le bloc ci-dessous se copie tel quel.

```text
Constats de chess sur le socle 0.2.0.

1. (1er déc. 2026) `socle handoff check` a refusé une passation parce que la session qui l'avait écrite a ensuite commité sur la même branche (une mise à jour du socle demandée par l'humain) sans la réécrire. Le refus suit la règle, mais le message dit « une autre session travaille sur le projet », ce qui était faux : les trois commits descendaient du commit de passation, sur sa propre branche. Proposition : distinguer ce cas (« la session d'avant a continué après sa passation sans la réécrire ») d'un travail parallèle, et faire avertir le hook de fin de tour quand une session commite après sa passation sans la réécrire.

2. (1er déc. 2026) `socle close --usage` sur un lot qui a couru sur plusieurs sessions, plusieurs comptes et plusieurs fenêtres de cinq heures rend un coût sans signification (L-0009 : « +57 points, 9 % → 66 % », entre deux fenêtres différentes). Proposition : signaler un coût dont le début et la fin ne tombent pas dans la même fenêtre, ou sommer les coûts session par session.

3. (1er déc. 2026) Le skill socle-batch dit de nommer « le lot d'avant » dans l'`après` d'un lot neuf, mais `socle close` refuse de clore un lot avant celui qu'il nomme. Un lot formé pendant que le précédent attend des runners (L-0012 pendant L-0011) ne se clôt donc pas sans réécrire son `après`. Proposition : que le skill dise « le dernier lot clos », ou que l'ordre des lots n'exige pas la clôture du précédent quand leurs tâches sont indépendantes.

4. (2 déc. 2026) `socle handoff write --scheduled` recule le départ à la remise à zéro de la semaine dès que l'utilisation plus le coût estimé passent 75 % (`PLAFONDS` dans handoff.py), sans option. L'humain qui a plusieurs comptes et bascule lui-même sur un autre quand le quota manque n'en veut pas (consigne de chess C-0011) : la garde imprimait un départ cinq jours plus tard pour une suite de quelques minutes, et l'agent a dû programmer la tâche à une autre heure que celle qu'elle imprime. Proposition : un réglage de la politique (le plafond de la semaine, ou « la semaine ne borne pas ») que la garde lit, et que la passation note.

5. (2 déc. 2026) Claude Code compacte désormais par défaut à 400 000 jetons au lieu de la fenêtre de 1M, pour éviter le sur-usage (réglage optionnel). Dans un projet équipé du socle, la conversation est déjà bornée : pas de lot nouveau au-delà de 150 000 jetons, changement de session à la fin d'un lot, avant une longue attente et près d'une limite. Atteindre 400 000 jetons y veut donc dire être au milieu d'un gros lot qui doit finir avant de changer de session, et c'est là qu'une compaction surprise coûte le plus : ce qui n'est pas encore écrit dans la mémoire (chiffres lus, constats de revue, sous-agents en cours) se perd dans le résumé, quand la procédure du socle fait l'inverse (écrire la mémoire, puis `/compact` à la demande de l'humain). Un lot qui atteint 400 000 jetons est mal dimensionné, mais cela se corrige à sa formation, pas par une compaction au milieu ; et l'événement est rare. Proposition : que l'installeur pose dans .claude/settings.json, qu'il gère déjà (il n'y réécrit que la clé `hooks`), `modelSettings.<modèle>.autoCompactWindow = 1000000` pour chaque modèle à 1M qu'emploient les sessions, modèles de repli compris (un modèle absent retombe au défaut sans le dire), et tienne cette liste à jour à chaque version. Les deux autres voies servent moins : la variable `CLAUDE_CODE_AUTO_COMPACT_WINDOW` d'un environnement cloud ne suit pas le dépôt d'un compte à l'autre ni en local, et `/autocompact` ne sert pas une session programmée. Ce qui est vérifié : les noms `autoCompactWindow`, `modelSettings` et `CLAUDE_CODE_AUTO_COMPACT_WINDOW` figurent dans le binaire de Claude Code 2.1.334 ; dans une session cloud de chess à cette version, le seuil était encore de 784 000 jetons (fenêtre de 980 000, source « model-default »), le défaut à 400 000 pas encore arrivé. Pas vérifié : l'ordre de priorité entre les trois voies, et l'écriture de la clé d'un modèle à suffixe `[1m]`.

6. (3 déc. 2026) L'ordre des jalons ne s'écrit que par `après`, qui bloque, et ce que `après` ne tranche pas, le numéro le tranche sans le dire. Le seul moyen d'ordonner deux jalons est qu'un jalon en attende un autre (FORMAT.md, « L'ordre du travail ») : une priorité sur un jalon est refusée, et rien ne dit « celui-ci d'abord, l'autre en parallèle ». Des jalons qui n'attendent que le même se rangent par identifiant (`Graphe.dans_l_ordre`, memory.py), donc par date de création, et cet ordre ne fait pas que s'afficher : les tâches prêtes des besoins du « prochain jalon » passent d'abord, si bien qu'un ordre que personne n'a choisi oriente le travail de l'agent. Chez chess, JA-0004, JA-0008 et JA-0009 n'attendaient que JA-0003 : la feuille de route les montrait 4, 5, 8, 9 sous « Ensuite », l'humain l'a lue comme la suite décidée, alors que la tâche prête du moment, sous « Maintenant », venait de JA-0008 ; et faire passer JA-0008 avant JA-0004 par `après` aurait fermé un cycle réel (un besoin de JA-0008 attendait un réseau que produit JA-0004), sans que rien ne le signale, faute d'arête. Pour les lots, `alertes()` dit déjà « leur ordre n'est pas déduit, il est choisi par leur identifiant » ; rien de tel pour les jalons. Propositions : un rang des jalons qui ordonne sans bloquer (ou la priorité admise sur un jalon), que la feuille de route et le choix des tâches prêtes suivent ; à défaut, l'alerte des lots étendue aux jalons ; et que `socle new milestone` demande où ranger le jalon neuf parmi les jalons ouverts.
```

## Transmis

- `socle archive` range une consigne levée dans le journal avec son texte
  exact, ce que `docs.copie` refuse quand une entrée du journal le cite
  déjà ; transmis par Théo le 30 nov. 2026, à corriger dans une version
  suivante (J-2026-11-30-W).
