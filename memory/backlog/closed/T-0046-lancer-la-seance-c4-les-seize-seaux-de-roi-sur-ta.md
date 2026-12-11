<!-- socle: couche=backlog zone=publique -->
# T-0046 — Lancer la séance C4, les seize seaux de roi, sur ta carte

> statut : fait · origine : J-2026-12-04-AB · besoin : B-0020 · pour : humain · lu : backlog@c31dd8d5 · ref : J-2026-12-11-C

Pour Théo, le dimanche 6 déc. après-midi, quand ta carte est libre
(J-2026-12-04-Z). La séance entraîne UN réseau, N10r16h512 : le réseau
qui joue, à seize seaux de roi au lieu de dix, avec les mêmes données et
la même recette. Le script `tools/seance-c4.sh` vérifie tout avant de
partir, s'arrête de lui-même à la moindre faute, et pousse le réseau sur
la branche `reseau/c4` dès qu'il a passé ses contrôles.

**Avant** : la pull request de L-0027 fusionnée dans `main`, qui apporte
le script et la disposition à seize seaux ; l'agent la fusionne à CI
verte, et le récap le dit. Le portable sur secteur, capot ouvert : le
blocage de la veille ne couvre ni le chargeur débranché ni le capot
rabattu (F-0020).

**1. L'essai, si ta carte a un quart d'heure de libre avant dimanche.**
Facultatif : il trouve une faute assez tôt pour que je la corrige avant
la séance. Dans un terminal :

```sh
cd ~/shallowred/chess
git switch main && git pull --ff-only
bash tools/seance-c4.sh essai
```

Ce que tu dois voir : des lignes `ok`, dont `419 jobs,
141284632:16809185651 parties:positions, celles de N10r10h512`, puis la
sortie de l'entraîneur (compilation, relecture des données, un superlot),
et pour finir :

- `ok essai-n10r16h512 — écart médian … (admis 15), maximal … (admis 50)` ;
- `un superlot en … s : le réseau entier en ~… h … min (~18 h 30
  attendues, d'après N10r10h512)` : un superlot de 90 à 100 s environ ;
- `ESSAI RÉUSSI — lancer : …`.

Si les données des n° 21 et 22, celles de la séance C3, sont encore dans
`~/shallowred/donnees/`, rien ne se télécharge ; sinon le script
télécharge ce qui manque (jusqu'à ~60 Go), et une relance reprend au job
qui manque. Une ligne `ÉCHEC` ou `ARRÊT`, ou `ESSAI ÉCHOUÉ` : ne lance
pas la suite, et envoie-moi `~/shallowred/seances/c4/resume.txt` avec la
fin de la sortie. Seule exception, `ARRÊT : main apporte une autre
version de ce script` : relance la même commande.

**2. La séance, dimanche après-midi**, dans un terminal :

```sh
cd ~/shallowred/chess
git switch main && git pull --ff-only
bash tools/seance-c4.sh tout veille
```

`veille` met la machine en veille à la fin ; sans ce mot, elle reste
allumée. Le script refait d'abord l'essai court, puis entraîne le réseau :
**environ 18 h 30**, une estimation (N10r10h512 en a pris 15 h 18, et
chaque seau de plus a coûté ~33 min à la séance C3). Lancée dimanche vers
15 h, elle finit lundi vers 9 h 30. Ce que tu dois voir à la fin :
`ok n10r16h512 — écart médian …`, puis `FIN : ok — le réseau sur
reseau/c4`. Une interruption : relance la même commande, elle reprend où
elle s'est arrêtée, mais le réseau en cours d'entraînement repart du
début.

**Ensuite** : dis-moi que la séance est finie ; je relève le réseau, je le
sonde et je lance son match contre N10r10h512 sur les runners. Ta carte
est libre dès la fin.

## Fait quand

- [x] la séance a tourné jusqu'à `FIN : ok` et le réseau est sur `reseau/c4`, ou Théo a envoyé le `resume.txt` d'un échec
