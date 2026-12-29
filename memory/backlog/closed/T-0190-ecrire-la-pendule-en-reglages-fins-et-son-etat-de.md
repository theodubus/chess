<!-- socle: couche=backlog zone=publique -->
# T-0190 — Écrire la pendule en réglages fins et son état de départ, puis mener sa campagne SPSA sur la base que laisse le θ de la recherche

> statut : fait · origine : J-2026-12-27-L · besoin : B-0167 · lu : backlog@6a96f064 · ref : J-2026-12-29-Q

Un seul commit révoqué porte les réglages, à la pendule d'aujourd'hui par défaut, sur le modèle de T-0179 :
- *la pendule en place, en plus fin* : les quatre douces en pour mille, l'horizon en seizièmes de coup, la dure, son plafond, l'incrément ;
- *des termes neufs, à zéro* : une cinquième classe de stabilité, à partir de douze itérations ; le retard à la pendule (T-0188) ; la stabilité du score, la part des nœuds du meilleur coup et la chute du score (T-0125), chacune
  recentrée pour que zéro soit la règle du jour et que le temps moyen bouge peu.

**La base** : celle que laisse le `θ` de T-0179. S'il gagne, le commit réglé le porte ; sinon, `main`. Rien ne part avant son verdict.

**Sans contrôle annoncé seulement**, avec incrément : la mort subite et le contrôle de tournoi ont leurs réglages propres, mesurés à leur cadence (T-0174, T-0176).

**Écrit le 27 déc.** (J-2026-12-27-O) : le commit `f211fa8a308afefb286ff32f82eb10d3a149d944`, révoqué aussitôt, la rustine `tools/attic/t0190-campagne-de-la-pendule.patch`, l'état `tools/spsa/pendule.txt` qu'elle porte.

**Rejoué sur la base du `θ` le 28 déc.** (J-2026-12-28-D) : le commit réglé est `0725172c933e9fc60bf5af05fd390ce3e304557b`, le même code. `f211fa8a` ne sert plus.

**La campagne est jouée** (J-2026-12-28-P) : 16 000 paires, aucune perte au temps, aucune grandeur au-delà de son pas. Son `θ` est dans la file, derrière T-0189, en deux temps.

**Adoptée** : +2,93 ± 1,79 à `8+0,08`, au second regard (J-2026-12-29-J). Son contrôle, huit jobs à `60+0,6`, est parti le 29 déc. ; il entre, sauf borne haute sous zéro.

**Entrée** le 29 déc. (J-2026-12-29-Q) : −3,16 ± 5,16 à `60+0,6`, sans perte démontrée ; elle compte dans le prochain contrôle de groupe, où elle est la première suspecte.

**Comment elle est entrée** (J-2026-12-29-L) : `tools/attic/t0190-entree-de-la-pendule.patch`, test du câblage compris. D-0135, qui nomme ses quatre tests, est validée (J-2026-12-29-O). En l'appliquant : au registre de l'attic, six rustines passent à « non », sa ligne les nomme ; puis cribler ses lignes, `tools/mutants.sh --in-diff`, et F-0010.

**Si son `θ` entre** : si le score ou sa chute y ont une pente, leurs deux seuils en centièmes se remesurent au réseau suivant.

## Fait quand

- [x] les réglages écrits, la pendule de `main` à la milliseconde près à leurs défauts, leurs tests, la rustine à l'attic
- [x] l'état de départ, les plages contre la perturbation de départ, le budget, la règle de fin et l'attendu au journal, avant le premier job
- [x] la campagne lancée, relevée, et son `θ` jugé en match
