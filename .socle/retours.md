# Retours de chess sur le socle

Les constats de l'agent sur le socle, tenus à jour au fil des sessions
(C-0010). Théo en demande le contenu quand il met le socle à jour, et le
transmet tel quel. Un retour bloquant, ou assez gênant pour demander une
mise à jour urgente, ne passe pas par ici : il se donne aussitôt à Théo,
en prompt. Un constat transmis passe à « Transmis », avec la version du
socle qui le corrige quand elle arrive.

## À transmettre

Version du socle en place : 0.2.0, mise à jour du 8 déc. 2026 (notes
jusqu'à 2026-12-07-p). Rien de nouveau depuis : le bloc des seize
constats du 5 déc. a été transmis pour cette mise à jour, et chacun est
rangé ci-dessous avec la note qui le corrige.

## Transmis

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
    de sa révocation, des tests absents de la branche par défaut : **pas
    corrigé à cette version**. À redire si une mesure sur un commit
    révoqué le rencontre de nouveau.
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
