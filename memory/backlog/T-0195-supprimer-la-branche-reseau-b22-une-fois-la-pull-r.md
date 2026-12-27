<!-- socle: couche=backlog zone=publique -->
# T-0195 — Supprimer la branche reseau/b22, une fois la pull request 497 fusionnée

> statut : ouvert · origine : J-2026-12-27-AC · besoin : B-0022 · pour : humain · branche : reseau/b22 · lu : backlog@3e16ab3c

**Pas avant la fusion de la 497**, qui porte ses trois réseaux dans `main` ; l'agent dit au récap quand c'est fait. Ensuite, sur [la page des branches](https://github.com/theodubus/chess/branches), la corbeille à droite de `reseau/b22`.

**Pourquoi elle ne sert plus** : les trois réseaux de D-0116 y sont poussés, et ses neuf fichiers sont recopiés à l'identique sous `reseaux/`. Leur provenance est au journal : J-2026-12-26-E, J-2026-12-27-F et J-2026-12-27-AC, tous trois entraînés au `main` `580bb674dccd12466cf7e6dcdf01225eac07ae28` par `tools/seance-b22.sh`.

## Fait quand

- [ ] les neuf fichiers confrontés objet par objet, `git rev-parse origin/reseau/b22:<chemin>` contre `origin/main:<chemin>` (l'agent)
- [ ] la branche absente de `git ls-remote --heads origin reseau/b22`
