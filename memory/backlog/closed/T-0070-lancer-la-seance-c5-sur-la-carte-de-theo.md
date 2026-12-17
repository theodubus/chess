<!-- socle: couche=backlog zone=publique -->
# T-0070 — Lancer la séance C5 sur la carte de Théo

> statut : fait · origine : J-2026-12-15-M · besoin : B-0021 · pour : humain · après : T-0069 · lu : backlog@b72ce88b · ref : J-2026-12-17-O

`pour : humain`. Théo lance `bash tools/seance-c5.sh essai`, puis, si
l'essai passe, `bash tools/seance-c5.sh tout` (le mode d'emploi, écrit
par T-0069). Une séance n'est lancée que quand Théo le dit.

**Prête le 15 déc.** (J-2026-12-15-AD) : le script `tools/seance-c5.sh`
entraîne deux réseaux, l'un après l'autre. D'abord `n10r16h512l`, le
réseau qui joue avec deux couches denses, 16 et 32, sur les données de
C4. Puis `e125te`, e125t refait à la recette en étapes de bullet, sur
ses données. Il vérifie tout avant de partir, s'arrête de lui-même à la
moindre faute, et pousse chaque réseau sur la branche `reseau/c5` dès
qu'il a passé ses contrôles.

**Avant** : la pull request qui apporte le script fusionnée dans `main`
(l'agent la fusionne à CI verte, et le récap le dit). Le portable sur
secteur, capot ouvert : le blocage de la veille ne couvre ni le chargeur
débranché ni le capot rabattu (F-0020). **~20 Go de place** pour les
points de sauvegarde et une seconde compilation. Les données sont
celles de C4 et de B-0023, déjà sur ta machine aux mêmes chemins, et ne
se retéléchargent pas ; s'il en manquait, jusqu'à 87 Go d'artefacts.
Le script vérifie la place.

**1. L'essai**, facultatif mais utile : il trouve une faute assez tôt
pour que je la corrige, et le premier réseau à couches n'a jamais été
écrit par bullet. Dans un terminal :

```sh
cd ~/shallowred/chess
git switch main && git pull --ff-only
bash tools/seance-c5.sh essai
```

Ce que tu dois voir : des lignes `ok`, dont `n10r16h512l : 419 jobs
appris, 141284632:16809185651 parties:positions, celles de sa base` et
`e125te : 79 jobs appris, 67587902:7182476895 parties:positions, celles
de sa base`, puis `n10r16h512l : 1676 fichiers .vf` et `e125te : 316
fichiers .vf`. Ensuite deux essais courts, chacun avec la sortie de
l'entraîneur (compilation, relecture des données, un superlot pour le
premier, quatre pour le second), et pour finir :

- `ok essai-n10r16h512l — écart médian … (admis 15), maximal … (admis 50)` ;
- `un premier superlot en … s : n10r16h512l en ~… h … min`, un
  superlot de 90 à 110 s environ ;
- `ok essai-e125te — écart médian …` et `un premier superlot en … s :
  e125te en ~… h … min`, de 85 à 100 s ;
- `la séance : ~… h … min d'entraînement` ;
- `ESSAI RÉUSSI — lancer : …`.

Une ligne `ÉCHEC` ou `ARRÊT`, ou `ESSAI ÉCHOUÉ` : ne lance pas la suite,
et envoie-moi `~/shallowred/seances/c5/resume.txt` avec la fin de la
sortie. Seule exception, `ARRÊT : main apporte une autre version de ce
script` : relance la même commande.

**2. La séance**, dans un terminal :

```sh
cd ~/shallowred/chess
git switch main && git pull --ff-only
bash tools/seance-c5.sh tout veille
```

`veille` met la machine en veille à la fin ; sans ce mot, elle reste
allumée. Le script refait les deux essais courts, puis entraîne les
deux réseaux : **environ 26 à 30 h**, ~17 h 30 à 21 h pour le premier
(C4 en a pris 17, et les couches coûtent un peu de calcul en plus), puis
~8 h 30 pour le second. Ce que tu dois voir à la fin : `ok n10r16h512l
— écart médian …`, `ok e125te — écart médian …`, puis `FIN : ok — les
deux réseaux sur reseau/c5`. Si elle s'arrête en route (coupure,
panne), relancer la même commande reprend où elle s'est arrêtée, sans
refaire ce qui est poussé : une coupure ne perd que le réseau en cours,
qui repart de zéro. Si elle finit par `FIN : ÉCHEC`,
envoie-moi le `resume.txt`.

## Fait quand

- [x] les réseaux de la séance sont poussés sur `reseau/c5`, ou la raison de leur refus est au journal (J-2026-12-17-O)
