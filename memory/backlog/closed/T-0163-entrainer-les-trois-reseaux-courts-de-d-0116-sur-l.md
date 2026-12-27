<!-- socle: couche=backlog zone=publique -->
# T-0163 — Entraîner les trois réseaux courts de D-0116 sur la carte de Théo, une nuit chacun

> statut : fait · origine : J-2026-12-25-Y · besoin : B-0022 · pour : humain · après : T-0160 · branche : reseau/b22 · lu : backlog@2aabb1f1 · ref : J-2026-12-27-AC

`pour : humain`. Trois réseaux, un par nuit, avec **la même commande chaque soir**. Théo lance quand il veut ; rien ne presse, et une nuit
sautée ne gêne pas.

**Ce que c'est** : trois réseaux courts, à moitié de l'entraînement habituel, qui disent quelle forme mérite l'entraînement long. Dans
l'ordre : la base (~8 h 45), le large à 768 neurones (~13 h 45), les seize jeux de poids finaux (~8 h 45). Aucun n'est fait pour entrer dans
le moteur.

**Avant** : la pull request qui apporte le script fusionnée dans `main` (l'agent le dit au récap). Le portable sur secteur, capot ouvert : le
blocage de la veille ne couvre ni le chargeur débranché ni le capot rabattu (F-0020). `donnees/b24` et `donnees/b23` toujours sur le
portable, et 24 Go libres pour l'essai des trois.

**1. L'essai, une seule fois**, ~40 minutes, la carte occupée. Il fait trois courts entraînements et dit la durée de chaque réseau :

```sh
cd ~/shallowred/chess
git switch main && git pull --ff-only
bash tools/seance-b22.sh essai
```

Ce qui doit s'afficher : des lignes `ok`, trois fois `un premier superlot en … s`, puis `ESSAI RÉUSSI`.

**2. Chaque soir, trois soirs** :

```sh
cd ~/shallowred/chess
bash tools/seance-b22.sh nuit veille
```

Elle dit `cette nuit : …`, refait un court essai d'une dizaine de minutes, puis `lance   …`. À la fin, `FIN : ok`, et le portable se met en
veille. Sans `veille`, il reste allumé. Au troisième, `LA SÉANCE EST FINIE`.

**Une ligne `ÉCHEC` ou `ARRÊT`** : envoyer `~/shallowred/seances/b22/resume.txt` à l'agent. Deux exceptions, où il suffit de relancer la même
commande : `main apporte une autre version de ce script`, et `le téléchargement de … a échoué`. **La branche `reseau/b22` se garde** jusqu'à la
fin : c'est là que le script voit ce qui est fait.

**Où ça en est, le 27 déc.** : la base est poussée et mesurée (J-2026-12-26-S), le large poussé le 26 au soir (`40ad2dfe`) ; la troisième, les seize sorties, lancée par Théo le 27 vers 11 h 48, poussée à 22 h 15 (J-2026-12-27-AC).

## Fait quand

- [x] les trois réseaux poussés sur `reseau/b22`, ou l'échec rapporté avec `resume.txt` — le troisième à 22 h 15 le 27 déc., `926fc22d` (J-2026-12-27-AC)
