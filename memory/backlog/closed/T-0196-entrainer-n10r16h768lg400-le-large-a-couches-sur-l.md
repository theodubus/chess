<!-- socle: couche=backlog zone=publique -->
# T-0196 — Entraîner n10r16h768lg400, le large à couches, sur la carte de Théo, une quinzaine d'heures

> statut : fait · origine : J-2026-12-27-AJ · besoin : B-0169 · branche : reseau/b169 · lu : backlog@1773fec8 · ref : J-2026-12-29-A

**Lancé par Théo le 28 déc. vers 11 h 50**, heure de Paris (D-0130, J-2026-12-28-J). Son geste est fait : ne plus le lui demander. Fin attendue vers 3 h 30 le 29, de 2 h à 5 h 30 ; le script pousse alors le réseau sur `reseau/b169`, que l'agent relève.

**Ce que c'est** : un seul réseau, 768 neurones et deux petites couches de plus, sur les données déjà au portable. ~15 h 30, de 14 h à 17 h 30.

**Avant** : le portable sur secteur, capot ouvert ; `donnees/b24` et `donnees/b23` toujours là, et 10 Go libres.

```sh
cd ~/shallowred/chess
git switch main && git pull --ff-only
bash tools/seance-b169.sh nuit veille
```

Elle commence par un essai d'une quinzaine de minutes, qui dit si le réseau tient dans les 4 Go de la carte et combien d'heures il prendra ; attendre la ligne `lance   n10r16h768lg400` avant de s'éloigner. À la fin, `LA SÉANCE EST FINIE`, et le portable se met en veille. Sans `veille`, il reste allumé.

**Pour une pause** : `Ctrl+Z` fige, `fg` reprend sans rien perdre. Un arrêt franc fait repartir de zéro.

**Une ligne `ÉCHEC` ou `ARRÊT`** : envoyer `~/shallowred/seances/b169/resume.txt` à l'agent.

## Fait quand

- [x] le réseau poussé sur `reseau/b169`, ou l'échec rapporté avec `resume.txt` : poussé le 29 déc. à 3 h 24, relevé en J-2026-12-29-A
