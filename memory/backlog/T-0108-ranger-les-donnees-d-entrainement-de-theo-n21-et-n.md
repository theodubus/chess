<!-- socle: couche=backlog zone=publique -->
# T-0108 — Ranger les données d'entraînement de Théo : n21 et n22 retirés du portable, b23 puis b24 copiés sur le disque dur

> statut : ouvert · origine : J-2026-12-22-AJ · pour : humain · besoin : B-0150 · lu : backlog@2fc39736

`pour : humain`. Pourquoi : B-0150. Dans un même terminal, `DISQUE` étant
le dossier du disque dur qui contient `n21`, `n22` et `leela`.

**1. n21 et n22 hors du portable**, avant l'essai de T-0107, ~70 Go
rendus. La commande compare chaque octet avec le disque dur et n'efface
que si tout est identique :

```sh
D=~/shallowred/donnees
DISQUE="/chemin/du/disque"

for g in n21 n22; do diff -rq "$D/$g" "$DISQUE/$g" && rm -r "$D/$g" && echo "$g : copie vérifiée, retiré du portable"; done
```

**2. b23 entier sur le disque dur**, ~45 Go :

```sh
cp -r "$D/b23" "$DISQUE/" && diff -rq "$D/b23" "$DISQUE/b23" && echo "b23 : copie vérifiée"
```

**3. Du portable, la part de b23 qu'aucun entraînement prévu ne lit**,
~15 Go, une fois l'étape 2 finie sur `copie vérifiée`. Le dernier nombre
imprimé doit être 79 :

```sh
awk -F'\t' '!/^#/ && $1!="run" && !($4=="appris" && $5==1250){print $1}' ~/shallowred/chess/tools/b23-jobs.tsv | while read -r r; do [ -d "$DISQUE/b23/$r" ] && [ -d "$D/b23/$r" ] && rm -r "$D/b23/$r"; done
ls "$D/b23" | wc -l
```

**4. Après la séance de T-0107**, `b24` de même sur le disque dur, avant le
15 mars 2027, où GitHub commence à l'effacer (F-0005) :

```sh
cp -r "$D/b24" "$DISQUE/" && diff -rq "$D/b24" "$DISQUE/b24" && echo "b24 : copie vérifiée"
```

## Fait quand

- [ ] les étapes 1 à 3 faites, dites par Théo
- [ ] `b24` copié sur le disque dur après la séance, dit par Théo
