<!-- socle: couche=backlog zone=publique -->
# B-0107 — Une attente au premier plan est refusée à l'agent par un hook (D-0074)

> statut : fait · origine : J-2026-12-14-D · lu : backlog@78eb503d · ref : J-2026-12-15-I

L'agent bloque les messages de Théo en attendant au premier plan, par
une boucle `until … ; do sleep … ; done` sur une CI, un run ou un
fichier : une demi-douzaine le 12 déc., d'où C-0014@50061edf, puis huit
le 14 déc. malgré elle (J-2026-12-14-D). Théo a validé le 14 déc. un
hook de chess qui les refuse (D-0074@64d4d832), et un constat au socle
(n° 7 des retours au socle, fichier retiré le 24 déc. 2026).

## Modèle de menace

Celui de D-0074@64d4d832, validé tel quel :
- **il arrête** une commande Bash au premier plan qui contient une
  boucle d'attente — `while` ou `until` dont le corps fait `sleep` — ou
  qui suit un run jusqu'à sa fin (`gh run watch`, `gh pr checks
  --watch`) ; le refus dit de la relancer en arrière-plan ou par
  `Monitor`, puis de rendre la main ;
- **il laisse passer** la même commande en arrière-plan, `Monitor`, une
  boucle sans `sleep`, un `sleep` seul (D-0075 retire de cette liste la
  boucle `for` de quelques essais) ;
- **hors de son modèle** : une commande longue qui travaille sans
  attendre, un script qui attend à l'intérieur, une boucle écrite dans
  un fichier puis lancée.

**Corrigé par D-0075@f8815274** (J-2026-12-14-E, J-2026-12-14-F) :
quatre des huit boucles du 14 déc. étaient des `for` avec `sleep`, que
ce modèle laissait passer. Théo a validé de les refuser aussi : **toute
boucle `while`, `until` ou `for` dont le corps fait `sleep`** est
refusée au premier plan ; les tentatives d'un push passent en
arrière-plan.

## Satisfait quand

- [x] le hook refuse, dans son auto-test, les huit boucles du 14 déc. et laisse passer les cas que D-0074 nomme
- [x] il est déclaré dans les réglages de Claude Code par Théo, et l'auto-test des hooks vérifie sa déclaration et sa trace de déclenchement
