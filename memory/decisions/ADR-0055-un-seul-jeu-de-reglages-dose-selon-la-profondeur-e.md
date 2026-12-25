<!-- socle: couche=decisions zone=publique -->
# ADR-0055 — Un seul jeu de réglages, dosé selon la profondeur, et un contrôle à cadence longue avant qu'un gros changement n'entre

> statut : acceptée · date : 2026-12-25 · ref : ADR-0029@a59fbd45, ADR-0054@886030d5, F-0016@aa6c88c1, J-2026-12-25-N@019db826 · lu : decisions@e7b904db

## Contexte

Nos changements entrent sur leur verdict à `8+0,08`. À `60+0,6`, le moteur du jour ne retrouve pas leurs gains : +1,58 ± 7,83 Elo pour
+18,3 attendus (J-2026-12-25-N). Théo veut un moteur fort à toutes les cadences (ADR-0029), sans rien perdre à celle où il l'est déjà, et
demande si les réglages ne devraient pas changer avec elle.

**Un interrupteur par cadence serait la mauvaise réponse.** Il double les réglages à régler et à mesurer. Il choisit entre deux verdicts à
± 2,6 et ± 5,5, donc souvent sur du bruit. Et il met la pendule dans la recherche, que rien ne reproduit plus à profondeur fixe. Or ce qui
change d'une cadence à l'autre, pour la recherche, c'est la profondeur, et elle la connaît à chaque nœud.

## Décision

1. **Un seul jeu de réglages.** Un changement qui gagne à une cadence et perd à l'autre est mal dosé selon la profondeur : il se garde là où il
   gagne, par une condition ou une pente sur la profondeur, cherchée à l'écran des profondeurs 12 et 16, puis mesurée aux deux cadences.
   La pendule, elle, suit le temps, comme aujourd'hui.
2. **Un gros changement se contrôle à cadence longue avant d'entrer** : à +5 ou plus à `8+0,08`, ou si son arbre change de sens entre les
   profondeurs 12 et 16, il joue huit jobs à `60+0,6`, ± 5,5. Il entre, sauf borne haute sous zéro.
3. **Les petits se contrôlent en groupe** : quand les verdicts entrés depuis le dernier contrôle cumulent +10, seize jobs à `60+0,6`, ± 3,9,
   `main` contre le `main` de ce contrôle-là. Une borne haute sous la moitié du cumul ouvre la recherche du fautif.

## Conséquences

Un contrôle coûte huit jobs de 4 h 20, à peu près un match de plus, pour les seuls gros changements. **Ce qu'il ne voit pas** : une perte de 2
ou 3 Elo, et `40/15` lui-même, vingt-deux secondes par coup contre deux ; la série contre des moteurs classés le couvre, à ± 20. Pour
défaire : retirer la règle du skill `rendre-un-verdict`. Ce qui rouvrirait l'interrupteur : un réglage qui perd à une cadence et qu'aucun
dosage selon la profondeur ne rattrape.
