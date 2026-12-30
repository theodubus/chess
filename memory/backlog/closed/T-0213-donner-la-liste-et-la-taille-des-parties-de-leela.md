<!-- socle: couche=backlog zone=publique -->
# T-0213 — Donner la liste et la taille des parties de Leela relues par BT4, depuis le portable de Théo

> statut : fait · origine : J-2026-12-30-N · pour : humain · besoin : B-0053 · lu : backlog@d0b43426 · ref : J-2026-12-30-R

**Ce que c'est** : le mélange avec les données de Leela (T-0208) attend de savoir ce que pèsent deux jeux de parties récents, avant de choisir. L'environnement de session n'a pas accès à `huggingface.co` ; le portable de Théo, si. Rien ne se télécharge, la commande n'imprime qu'une liste.

```sh
for d in linrock_relabel_1 linrock_relabel_2; do echo "== $d"; curl -s "https://huggingface.co/api/datasets/vondele/$d/tree/main" | python3 -c 'import json,sys; [print(f["path"], round(f.get("size",0)/1e9,1), "Go") for f in json.load(sys.stdin)]'; done
```

Coller le résultat dans la session, tel quel. Une erreur se colle aussi : l'adresse n'a pas pu être essayée d'ici.

## Fait quand

- [x] la liste des fichiers et leurs tailles, ou l'erreur, collée par Théo et notée dans T-0208 (J-2026-12-30-R)
