<!-- socle: couche=backlog zone=publique -->
# T-0107 — Lancer la séance de B-0148 sur la carte de Théo : n10r16h512f, puis n10r16h512g s'il laisse la carte une seconde nuit

> statut : ouvert · origine : J-2026-12-22-AC · besoin : B-0148 · pour : humain · après : T-0103 · lu : backlog@1da8bfc6

`pour : humain`. Théo lance `bash tools/seance-b148.sh essai`, puis, si
l'essai passe, `bash tools/seance-b148.sh tout veille`. Une séance n'est
lancée que quand Théo le dit.

**Ce que c'est** : un réseau, `n10r16h512f`, à l'architecture et à la
recette de celui qui joue, mais appris sur les parties de la tranche de
B-0024, étiquetées par un réseau plus fort. Gain estimé : +4 à +14 Elo,
confiance faible. Le script vérifie tout avant de partir, s'arrête de
lui-même à la moindre faute, et pousse le réseau sur `reseau/b148`.

**Avant** : la pull request qui apporte le script fusionnée dans `main`
(l'agent le dit au récap). Le portable sur secteur, capot ouvert : le
blocage de la veille ne couvre ni le chargeur débranché ni le capot rabattu
(F-0020).

**La place : ~85 Go** au premier lancement, 73 de données et 12 pour les
points de sauvegarde. Le script la vérifie avant de télécharger et, s'il en
manque, liste ce qui l'occupe le plus. Dans ce cas, `donnees/n21` et
`donnees/n22` peuvent partir de la machine : cette séance ne les lit pas, et
tu en as la copie sur ton disque dur (B-0077).

**1. L'essai** : le téléchargement de 62 Go, selon ta connexion, puis une
dizaine de minutes. Dans un terminal :

```sh
cd ~/shallowred/chess
git switch main && git pull --ff-only
bash tools/seance-b148.sh essai
```

Ce que tu dois voir : des lignes `ok`, dont `ok      n10r16h512f : 191 jobs
appris, 159607764:16817294266 parties:positions, celles du plan` ;
`télécharge 191 jobs, 61 Go`, puis une ligne tous les vingt jobs ;
`ok      n10r16h512f : 764 fichiers .vf` ; la sortie de l'entraîneur ; pour
finir, `un premier superlot en … s`, de 87 à 91 s environ, et `ESSAI RÉUSSI
— lancer : …`.

Une ligne `ÉCHEC` ou `ARRÊT`, ou `ESSAI ÉCHOUÉ` : ne lance pas la suite, et
envoie-moi `~/shallowred/seances/b148/resume.txt` avec la fin de la sortie.
Deux exceptions, où il suffit de relancer la même commande : `main apporte
une autre version de ce script`, et `le téléchargement de … a échoué`, qui
reprend où il s'est arrêté.

**2. La séance**, 17 h 10 à 17 h 55, dans un terminal :

```sh
cd ~/shallowred/chess
bash tools/seance-b148.sh tout veille
```

Elle rejoue d'abord l'essai court, une dizaine de minutes, puis dit `lance
n10r16h512f`. Sans `veille`, la machine reste allumée à la fin. `FIN : ok — n10r16h512f
sur reseau/b148, …` : dis-le-moi, je le relève. `FIN : ÉCHEC` : envoie-moi
`~/shallowred/seances/b148/resume.txt` ; relancer la même commande reprend
où il s'est arrêté.

**3. Si tu laisses la carte une seconde nuit**, facultatif : un second
réseau, `n10r16h512g`, avec les parties de B-0023 en plus. J'en attends −1 à
+6 Elo contre le premier. Il lui faut 12 Go de plus, et 30 de plus encore si
`donnees/b23` n'est plus sur ta machine.

```sh
cd ~/shallowred/chess
bash tools/seance-b148.sh deux veille
```

Ce que tu dois voir : `déjà poussé  n10r16h512f — rien à refaire` ;
`ok      n10r16h512g : 270 jobs appris, 227195666:23999771161
parties:positions, celles du plan` ; `télécharge 79 jobs, 26 Go`, seulement
si `donnees/b23` manque ; `ok      n10r16h512g : 1080 fichiers .vf` ;
l'essai court de `n10r16h512g`, puis `lance   n10r16h512g`, 17 h 10 à
17 h 55. À la fin, `FIN : ok — n10r16h512g sur reseau/b148, …` : dis-le-moi.
Un `ÉCHEC` ou un `ARRÊT` se traite comme à l'étape 1.

Lancée tout de suite à la place de l'étape 2, cette commande fait les deux
réseaux à la suite, ~35 h : un essai court pour chacun d'abord, et les deux
noms sur la ligne de fin.

**Où elle en est** : l'essai passé, la séance lancée par Théo le 22 déc.,
dite vers 18 h 43, en `tout veille` : `n10r16h512f` seul. Fin attendue le
23 déc. entre midi et 13 h.

## Fait quand

- [ ] la séance finie, `reseau/b148` poussée, ou son échec rapporté avec `resume.txt`
