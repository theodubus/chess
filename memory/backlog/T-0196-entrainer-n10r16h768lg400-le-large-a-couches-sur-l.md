<!-- socle: couche=backlog zone=publique -->
# T-0196 — Entraîner n10r16h768lg400, le large à couches, sur la carte de Théo, une quinzaine d'heures

> statut : ouvert · origine : J-2026-12-27-AJ · besoin : B-0169 · pour : humain · branche : reseau/b169 · lu : backlog@92578cdd

`pour : humain`. Validé par Théo le 28 déc. (D-0130). Il lance quand il veut ; rien ne presse.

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

- [ ] le réseau poussé sur `reseau/b169`, ou l'échec rapporté avec `resume.txt`
