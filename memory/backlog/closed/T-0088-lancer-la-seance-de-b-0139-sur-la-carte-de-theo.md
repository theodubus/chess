<!-- socle: couche=backlog zone=publique -->
# T-0088 — Lancer la séance de B-0139 sur la carte de Théo

> statut : fait · origine : J-2026-12-18-AA · besoin : B-0139 · pour : humain · après : T-0083 · lu : backlog@d114ec39 · ref : J-2026-12-21-A

`pour : humain`. Théo lance `bash tools/seance-b139.sh essai`, puis, si
l'essai passe, `bash tools/seance-b139.sh tout veille`. Une séance
n'est lancée que quand Théo le dit.

**Prête le 18 déc.** (J-2026-12-18-AA) : le script entraîne un seul
réseau, `n10r16h512e` — N10r16h512, le réseau qui joue, refait à la
recette en étapes, et rien d'autre ne change. Il vérifie tout avant de
partir, s'arrête de lui-même à la moindre faute, et pousse le réseau
sur la branche `reseau/b139` dès qu'il a passé ses contrôles. Son
verdict dit sous quelle recette entraîner le réseau de la tranche de
B-0024, dont les données finissent demain matin.

**Avant** : la pull request qui apporte le script fusionnée dans `main`
(l'agent la fusionne à CI verte, et le récap le dit). Le portable sur
secteur, capot ouvert : le blocage de la veille ne couvre ni le chargeur
débranché ni le capot rabattu (F-0020). **~12 Go de place** pour les
points de sauvegarde ; le script la vérifie. Les données sont celles de
C4, déjà sur ta machine aux mêmes chemins, et ne se retéléchargent pas.

**1. L'essai**, quelques minutes, dans un terminal :

```sh
cd ~/shallowred/chess
git switch main && git pull --ff-only
bash tools/seance-b139.sh essai
```

Ce que tu dois voir : des lignes `ok`, dont `ok      419 jobs appris,
141284632:16809185651 parties:positions, celles de N10r16h512` et
`ok      1676 fichiers .vf` ; puis la sortie de l'entraîneur (sa
compilation, la relecture des données, quatre superlots, un par
étape) ; pour finir, `un premier superlot en … s : n10r16h512e en ~… h
… min`, de 86 à 91 s environ, et `ESSAI RÉUSSI — lancer : …`.

Une ligne `ÉCHEC` ou `ARRÊT`, ou `ESSAI ÉCHOUÉ` : ne lance pas la suite,
et envoie-moi `~/shallowred/seances/b139/resume.txt` avec la fin de la
sortie. Seule exception, `ARRÊT : main apporte une autre version de ce
script` : relance la même commande.

**2. La séance**, ~17 h, dans un terminal :

```sh
cd ~/shallowred/chess
bash tools/seance-b139.sh tout veille
```

Sans `veille`, la machine reste allumée à la fin. À la fin, `FIN : ok —
le réseau sur reseau/b139, …` : dis-le-moi, je le relève. `FIN : ÉCHEC`
: envoie-moi `~/shallowred/seances/b139/resume.txt` ; relancer la même
commande reprend où il s'est arrêté.

## Fait quand

- [x] la séance finie, `reseau/b139` poussée, ou son échec rapporté avec `resume.txt`
