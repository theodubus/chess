<!-- socle: couche=backlog zone=publique -->
# L-0037 — Lot du hook qui refuse une attente au premier plan (T-0062)

> statut : fait · origine : J-2026-12-15-B · lu : backlog@8bdfe0d4 · après : T-0062 · utilisation-début : 10 % @ 2026-12-15T12:00:00Z, 31 % @ 2026-12-21T14:00:00Z · ref : J-2026-12-15-E · utilisation-fin : 34 % @ 2026-12-15T12:00:00Z, 34 % @ 2026-12-21T14:00:00Z

Le hook de D-0074@64d4d832 et D-0075@f8815274 : son script dans
`.claude/hooks/`, ses cas dans `tools/verify-hooks.sh`, le dispositif
nommé dans `AGENTS.md`. Il pose un garde-fou : relu par un relecteur
sans contexte avant le push. Sa déclaration dans `.claude/settings.json`,
fichier protégé, est à Théo : une tâche `pour : humain` suit le lot.

## Revues

### Passe 1 — 2026-12-15

Commits : 0a9cbcc..677e8b3

- Bloquant : un commentaire `#` sur une commande de plusieurs lignes masquait la boucle d'attente qui le suit (la fin de ligne remplacée avant le découpage) ; corrigé, un cas qui échoue sur l'ancien code
- Ouvre : rien
