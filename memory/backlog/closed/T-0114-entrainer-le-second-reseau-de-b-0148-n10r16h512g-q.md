<!-- socle: couche=backlog zone=publique -->
# T-0114 — Entraîner le second réseau de B-0148, n10r16h512g, quand Théo est prêt

> statut : fait · origine : J-2026-12-22-AV · besoin : B-0148 · pour : humain · après : T-0107 · lu : backlog@ab40d2fc · ref : J-2026-12-24-K

`pour : humain`. **Lancé par Théo le 23 déc., dit vers 14 h, heure de Paris** ;
fin attendue le 24 déc. entre ~7 h 15 et 8 h 30, à la durée de `n10r16h512f`.
Reste à dire qu'il est fini, ou à envoyer `resume.txt`.

**Ce que c'est** : un second réseau, à la même architecture et à la même
recette, appris sur les parties du premier et sur celles de B-0023 à 1 250
nœuds en plus, soit × 1,43 de données. Gain estimé : −1 à +6 Elo contre le
premier, confiance faible.

**Avant** : le portable sur secteur, capot ouvert, et 12 Go libres.
`donnees/b24` et ce qui reste de `donnees/b23` doivent être encore sur le
portable ; sinon le script les retélécharge, 26 Go pour b23. **La branche
`reseau/b148` doit exister encore** : c'est là que le script voit le premier
réseau fait, et sans elle il le recommencerait. L'agent ne la donne donc pas
à supprimer avant la fin de cette tâche (D-0073).

**La commande**, ~17 h 30 de carte, dans un terminal :

```sh
cd ~/shallowred/chess
bash tools/seance-b148.sh deux veille
```

Ce que tu dois voir : `déjà poussé  n10r16h512f — rien à refaire` ;
`ok      n10r16h512g : 270 jobs appris, 227195666:23999771161
parties:positions, celles du plan` ; `ok      n10r16h512g : 1080 fichiers
.vf` ; l'essai court, une dizaine de minutes, puis `lance   n10r16h512g`. À la
fin, `FIN : ok — n10r16h512g sur reseau/b148, …` : dis-le-moi, je le relève.

Une ligne `ÉCHEC` ou `ARRÊT` : envoie-moi
`~/shallowred/seances/b148/resume.txt`. Deux exceptions, où il suffit de
relancer la même commande : `main apporte une autre version de ce script`, et
`le téléchargement de … a échoué`. Si `lance   n10r16h512f` apparaît, arrête
avec Ctrl+C et dis-le-moi : il refait le premier réseau.

## Fait quand

- [x] `n10r16h512g` poussé sur `reseau/b148` le 24 déc. à 7 h 18, heure de Paris, relevé dans tous ses attendus (J-2026-12-24-K)
