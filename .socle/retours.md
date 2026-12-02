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
```

## Transmis

- `socle archive` range une consigne levée dans le journal avec son texte
  exact, ce que `docs.copie` refuse quand une entrée du journal le cite
  déjà ; transmis par Théo le 30 nov. 2026, à corriger dans une version
  suivante (J-2026-11-30-W).
