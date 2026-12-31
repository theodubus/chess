<!-- socle: couche=backlog zone=publique -->
# T-0212 — Entraîner n10r16h512mg400, le réseau à menaces plus large, sur la carte de Théo, vingt-deux heures environ

> statut : fait · origine : J-2026-12-30-M · pour : humain · branche : reseau/b117b · besoin : B-0117 · lu : backlog@92fba5f2 · ref : J-2026-12-31-N

**Lancé par Théo le 30 déc.**, dit vers 14 h 05, heure de Paris : « Entraînement lancé ». L'essai passe à 14 h 20 et annonce ~13 h 32 : fin attendue le 31 vers 4 h 30, 10 h 30 au plus tard (J-2026-12-30-S), poussé sur `reseau/b117b` ; son relevé et son match suivent J-2026-12-30-M.

**Ce que c'est** : un seul réseau, le jumeau plus large de celui qui vient de gagner +11,63 Elo : 512 unités au lieu de 384, aux mêmes données et à la même recette. Il se mesure ensuite contre lui, et dit quelle largeur donner à l'entraînement long. J'en attends +6 Elo, entre −2 et +14 (J-2026-12-30-M).

**Quand** : quand Théo le veut, la carte est libre. Aucun verdict n'est à attendre, et le script ne dépend pas de ce que `main` devient d'ici là.

**Combien** : environ vingt-deux heures, de 19 à 27. L'essai du début le dit en un quart d'heure ; au-delà de trente heures annoncées, le script s'arrête sans rien lancer.

**Avant** : le portable sur secteur, capot ouvert ; `donnees/b24` et `donnees/b23` toujours là, et 29 Go libres.

```sh
cd ~/shallowred/chess
git switch main && git pull --ff-only
bash tools/seance-b117b.sh nuit veille
```

Attendre la ligne `lance   n10r16h512mg400` avant de s'éloigner. À la fin, `LA SÉANCE EST FINIE`, et le portable se met en veille ; sans `veille`, il reste allumé. **Pour une pause** : `Ctrl+Z` fige, `fg` reprend sans rien perdre ; un arrêt franc fait repartir de zéro.

**Une ligne `ÉCHEC` ou `ARRÊT`** : envoyer `~/shallowred/seances/b117b/resume.txt` à l'agent.

## Fait quand

- [x] le réseau poussé sur `reseau/b117b`, ou l'échec rapporté avec `resume.txt`
