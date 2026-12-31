<!-- socle: couche=backlog zone=publique -->
# T-0217 — Lire la licence et les noms exacts des parties de Leela relues par BT4, depuis le portable de Théo

> statut : fait · origine : J-2026-12-31-L · pour : humain · besoin : B-0053 · lu : backlog@96a2b905 · ref : J-2026-12-31-O

**Ce que c'est** : la prochaine séance de ta carte mêle à nos positions des parties de Leela, l'autre grand moteur libre à réseau, relues par son meilleur réseau (T-0208). Tu as déjà donné la liste et les tailles arrondies ; il me manque la licence, qui dit si on a le droit de s'en servir, et le nom exact, la taille exacte et l'empreinte de chaque fichier, que le script de la séance vérifiera avant d'entraîner. L'environnement de session n'a pas accès à `huggingface.co` ; ton portable, si.

**Quand** : dès que tu peux, deux minutes ; rien ne se télécharge, la commande n'imprime qu'une liste. Elle ne gêne pas un entraînement en cours.

```sh
for d in linrock_relabel_1 linrock_relabel_2; do echo "== $d"; curl -s "https://huggingface.co/api/datasets/vondele/$d?blobs=true" | python3 -c 'import json,sys; d=json.load(sys.stdin); print("licence", (d.get("cardData") or {}).get("license"), [t for t in d.get("tags",[]) if "license" in t]); [print(f["rfilename"], f.get("size"), (f.get("lfs") or {}).get("sha256")) for f in d["siblings"] if ".q." not in f["rfilename"]]'; curl -sL "https://huggingface.co/datasets/vondele/$d/raw/main/README.md" | head -40; done
```

Coller le résultat dans la session, tel quel. Une erreur se colle aussi : l'adresse n'a pas pu être essayée d'ici, seule la lecture de la réponse l'a été, sur une réponse fabriquée.

## Fait quand

- [x] la licence, les noms, les tailles et les empreintes, ou l'erreur, collés par Théo et notés dans T-0208
