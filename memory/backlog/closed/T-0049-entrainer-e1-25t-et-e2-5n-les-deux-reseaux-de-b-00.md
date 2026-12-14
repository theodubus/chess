<!-- socle: couche=backlog zone=publique -->
# T-0049 — Entraîner E1.25t et E2.5n, les deux réseaux de B-0023, sur ta carte

> statut : fait · origine : J-2026-12-08-E · besoin : B-0023 · pour : humain · après : T-0048, T-0046 · lu : backlog@cd248838 · ref : J-2026-12-14-C

Pour Théo, après la séance C4 (T-0046) et la génération (T-0048) : les
deux réseaux du protocole de J-2026-12-08-E, sur ta carte, par un script
de séance que l'agent écrit et éprouve d'abord (skill
`preparer-une-seance`).

**Prête le 12 déc.** (J-2026-12-12-R) : le script `tools/seance-b23.sh`
entraîne deux réseaux à l'architecture qui joue, `e125t` (données
étiquetées à 1 250 nœuds) puis `e25n` (à 2 500), vérifie tout avant de
partir, s'arrête de lui-même à la moindre faute, et pousse chaque réseau
sur la branche `reseau/b23` dès qu'il a passé ses contrôles.

**Avant** : la pull request qui apporte le script fusionnée dans `main`
(l'agent la fusionne à CI verte, et le récap le dit). Le portable sur
secteur, capot ouvert : le blocage de la veille ne couvre ni le chargeur
débranché ni le capot rabattu (F-0020). **~57 Go de place** : 39,4 Go
d'artefacts à télécharger (~45 Go décompressés) et 12 Go de points de
sauvegarde ; le script le vérifie.

**1. L'essai**, facultatif mais utile : il télécharge les données (une
relance reprend au job qui manque) et trouve une faute assez tôt pour que
je la corrige. Dans un terminal :

```sh
cd ~/shallowred/chess
git switch main && git pull --ff-only
bash tools/seance-b23.sh essai
```

Ce que tu dois voir : des lignes `ok`, dont `e125t : 79 jobs appris à
1250 nœuds, 67587902:7182476895 parties:positions` et `e25n : 79 jobs
appris à 2500 nœuds, 30620548:3562901622 parties:positions`, puis
`632 fichiers .vf, 158 jobs`, la sortie de l'entraîneur (compilation,
relecture des données, un superlot), et pour finir :

- `ok essai-b23 — écart médian … (admis 15), maximal … (admis 50)` ;
- `un superlot en … s : chaque réseau en ~… h … min, 2 à entraîner` : un
  superlot de 85 à 100 s environ ;
- `ESSAI RÉUSSI — lancer : …`.

Une ligne `ÉCHEC` ou `ARRÊT`, ou `ESSAI ÉCHOUÉ` : ne lance pas la suite,
et envoie-moi `~/shallowred/seances/b23/resume.txt` avec la fin de la
sortie. Seule exception, `ARRÊT : main apporte une autre version de ce
script` : relance la même commande.

**2. La séance**, dans un terminal :

```sh
cd ~/shallowred/chess
git switch main && git pull --ff-only
bash tools/seance-b23.sh tout veille
```

`veille` met la machine en veille à la fin ; sans ce mot, elle reste
allumée. Le script refait l'essai court, puis entraîne les deux réseaux :
**environ 17 h**, ~8 h 30 chacun (C4, même architecture, a pris 76,5 s
par superlot). Ce que tu dois voir à la fin : `ok e125t — écart médian
…`, `ok e25n — écart médian …`, puis `FIN : ok — les deux réseaux sur
reseau/b23`. Si elle s'arrête en route (coupure, panne), relancer la même
commande reprend où elle s'est arrêtée, sans refaire ce qui est poussé ;
si elle finit par `FIN : ÉCHEC`, envoie-moi le `resume.txt`.

## Fait quand

- [x] les deux réseaux ont passé leur confrontation et sont poussés, ou Théo a envoyé le `resume.txt` d'un échec
