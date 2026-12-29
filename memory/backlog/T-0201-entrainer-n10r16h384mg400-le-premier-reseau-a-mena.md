<!-- socle: couche=backlog zone=publique -->
# T-0201 — Entraîner n10r16h384mg400, le premier réseau à menaces, sur la carte de Théo, une vingtaine d'heures

> statut : en cours · origine : J-2026-12-28-AB · besoin : B-0117 · branche : reseau/b117 · lu : backlog@b924d1fd

**Lancé par Théo le 29 déc. vers 11 h 10**, heure de Paris (J-2026-12-29-L). Son geste est fait : ne plus le lui demander. Fin attendue le 30 vers 7 h, de 23 h le 29 à 17 h ; le script pousse alors le réseau sur `reseau/b117`, que l'agent relève. **`tools/seance-b117.sh` ne se touche pas d'ici là** : relancé, il s'arrêterait sur une version différente.

**Ce que c'est** : un seul réseau, le premier qui voie quelle pièce en attaque quelle autre, comme ceux des moteurs les plus forts. Il se mesure ensuite contre n10r16h512g400, son jumeau sans menaces, et dit si l'entraînement long doit en porter. J'en attends entre −35 et +30 Elo, vers zéro : il ralentit le moteur, et rien n'a encore mesuré chez nous ce qu'il rend (J-2026-12-28-W).

**Quand** : quand Théo le veut, une fois n10r16h768lg400 fini et poussé (T-0196). Son verdict n'est pas à attendre.

**Combien** : une vingtaine d'heures, de 12 à 30, jamais mesuré. L'essai du début le dit en un quart d'heure ; au-delà de trente heures annoncées, le script s'arrête sans rien lancer.

**Avant** : le portable sur secteur, capot ouvert ; `donnees/b24` et `donnees/b23` toujours là, et 22 Go libres.

```sh
cd ~/shallowred/chess
git switch main && git pull --ff-only
bash tools/seance-b117.sh nuit veille
```

Attendre la ligne `lance   n10r16h384mg400` avant de s'éloigner. À la fin, `LA SÉANCE EST FINIE`, et le portable se met en veille ; sans `veille`, il reste allumé. **Pour une pause** : `Ctrl+Z` fige, `fg` reprend sans rien perdre ; un arrêt franc fait repartir de zéro.

**Une ligne `ÉCHEC` ou `ARRÊT`** : envoyer `~/shallowred/seances/b117/resume.txt` à l'agent.

## Fait quand

- [ ] le réseau poussé sur `reseau/b117`, ou l'échec rapporté avec `resume.txt`
