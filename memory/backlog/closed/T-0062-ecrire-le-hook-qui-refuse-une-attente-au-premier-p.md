<!-- socle: couche=backlog zone=publique -->
# T-0062 — Écrire le hook qui refuse une attente au premier plan, ses cas d'auto-test et sa doc (D-0074)

> statut : fait · origine : J-2026-12-14-D · besoin : B-0107 · lu : backlog@78eb503d · ref : J-2026-12-15-E

Un commit, sous D-0074@64d4d832 et D-0075@f8815274 validées : le script du hook à côté de
`.claude/hooks/no-fabricated-sha.sh`, sur son modèle (sa trace de
déclenchement, sa garde d'auto-test) ; ses cas dans
`tools/verify-hooks.sh`, le compte des cas attendus relevé ; le
dispositif nommé dans `AGENTS.md`, « Les dispositifs de chess », à
budget constant ; une entrée au journal. **Le cas qui vérifie sa
déclaration n'entre pas ici** : il vient avec la déclaration, que Théo
fait (la tâche suivante, `pour : humain`, lui donne le fichier complet
et la commande d'approbation), sans quoi l'auto-test rougirait en
l'attendant. Le lot passe juste après le verdict de T-0050, avant
T-0060 ; relu par un relecteur sans contexte (il pose un garde-fou).

## Fait quand

- [x] l'auto-test refuse les huit attentes du 14 déc., recopiées de J-2026-12-14-E, `for` compris (D-0075@f8815274), et passe les mêmes en arrière-plan et une boucle de lecture sans `sleep`
- [x] `tools/verify.sh` passe, et le dispositif est nommé dans `AGENTS.md`
