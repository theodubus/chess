<!-- socle: couche=backlog zone=publique -->
# T-0219 — Lancer la séance du mélange avec Leela sur la carte de Théo, seize heures environ, et 24 Go à télécharger

> statut : ouvert · origine : J-2026-12-31-T · pour : humain · branche : reseau/b53 · besoin : B-0053 · lu : backlog@af00be22

**Ce que c'est** : un seul réseau, le jumeau de celui qui joue, qui apprend aussi de deux mois de parties de Leela, l'autre grand moteur libre à réseau, relues par son meilleur réseau : un quart des positions vues. Tu as accepté de t'en servir (D-0141). Il se mesure ensuite contre celui qui joue : s'il gagne, il le remplace, et l'entraînement long se fera sur ce mélange. J'en attends +3 Elo, entre −6 et +12 (J-2026-12-31-T).

**Quand** : quand tu veux, la carte est libre. Aucun verdict n'est à attendre.

**Combien** : environ seize heures, de 14 à 21, plus le téléchargement de 24 Go au premier lancement. L'essai du début dit la durée ; au-delà de vingt heures annoncées, le script s'arrête sans rien lancer.

**Avant** : le portable sur secteur, capot ouvert ; `donnees/b24` et `donnees/b23` toujours là, et 46 Go libres. S'il en manque, le script le dit et s'arrête : les points de sauvegarde de `~/shallowred/chess/tools/nnue-train/n10r16h512mg400` peuvent s'effacer, sauf le dernier, qui finit par `-400`.

```sh
cd ~/shallowred/chess
git switch main && git pull --ff-only
bash tools/seance-b53.sh nuit veille
```

Attendre la ligne `lance   n10r16h384mg400bt` avant de s'éloigner ; elle vient après le téléchargement et l'essai court. À la fin, `LA SÉANCE EST FINIE`, et le portable se met en veille ; sans `veille`, il reste allumé. **Pour une pause** : `Ctrl+Z` fige, `fg` reprend sans rien perdre ; un arrêt franc fait repartir le réseau de zéro, pas le téléchargement.

**Une ligne `ÉCHEC` ou `ARRÊT`** : envoyer `~/shallowred/seances/b53/resume.txt` à l'agent.

## Fait quand

- [ ] le réseau poussé sur `reseau/b53`, ou l'échec rapporté avec `resume.txt`
