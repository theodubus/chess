<!-- socle: couche=backlog zone=publique -->
# T-0108 — Copier b24, les données du réseau en cours, sur le disque dur de Théo, une fois la séance finie

> statut : fait · origine : J-2026-12-22-AJ · pour : humain · besoin : B-0150 · après : T-0107 · lu : backlog@2fc39736 · ref : J-2026-12-23-AA

`pour : humain`. Pourquoi : B-0150. **Il ne reste que l'étape 4**, à faire
une fois la séance de T-0107 finie : Théo l'a redit le 22 déc. au soir
(J-2026-12-22-AZ). Dans un même terminal, `DISQUE` étant
le dossier du disque dur qui contient `n21`, `n22` et `leela`.

**1. n21 et n22 hors du portable, b23 sur le disque dur** : faits à la
main, dits par Théo le 22 déc. (J-2026-12-22-AM).

**2. Du portable, la part de b23 qu'aucun entraînement prévu ne lit**, les
79 jobs à 2 500 nœuds, ~14 Go. Le registre dit lesquels. La copie du
disque dur est identique, comparée par Théo le 22 déc. Le nombre imprimé
doit être 79. Chez Théo, `rm` demande confirmation : `-f`, et `xargs`, qui
ne lit pas la liste à la place de la réponse :

```sh
cd ~/shallowred/donnees/b23 && awk -F'\t' '!/^#/ && $4=="appris" && $5==2500{print $1}' ~/shallowred/chess/tools/b23-jobs.tsv | xargs rm -rf; ls | wc -l
```

**3. Les restes des entraînements passés**, ~50 Go. Le dernier point de
n10r16h512e et `target` restent :

```sh
cd ~/shallowred/chess/tools/nnue-train
find n10r16h512e -mindepth 1 -maxdepth 1 -type d ! -name '*-800' -exec rm -r {} +
rm -rf n10r16h512l.refuse-20261217-064527 n10r16h512 n10r10h512 e25n e125te e125t target-couches
rm -rf essai-n10r16h512l essai-n10r16h512e essai-n10r16h512 essai-e125te essai-b23
cd ~/shallowred/seances && rm -rf c3 c4 c5 b139 b23 n20 n20b n20c n20d n22
git -C ~/shallowred/chess worktree prune
```

**4. Après la séance de T-0107**, `b24` de même sur le disque dur, avant le
15 mars 2027, où GitHub commence à l'effacer (F-0005) :

```sh
D=~/shallowred/donnees
DISQUE="/chemin/du/disque"

cp -r "$D/b24" "$DISQUE/" && diff -rq "$D/b24" "$DISQUE/b24" && echo "b24 : copie vérifiée"
```

## Fait quand

- [x] les étapes 1 à 3 faites, dites par Théo (J-2026-12-22-AN)
- [x] `b24` copié sur le disque dur après la séance, dit par Théo (J-2026-12-23-AA)
