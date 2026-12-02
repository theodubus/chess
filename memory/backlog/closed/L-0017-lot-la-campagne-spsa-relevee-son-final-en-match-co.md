<!-- socle: couche=backlog zone=publique -->
# L-0017 — Lot — la campagne SPSA relevée, son θ final en match contre main

> statut : fait · origine : J-2026-12-02-Y · après : L-0016, T-0032 · lu : backlog@0d80dbe8 · utilisation-début : 1 %, 61 % · ref : ce commit · utilisation-fin : 40 %, 66 %

Le deuxième lot de JA-0003, qui sert B-0017 : T-0032 seule. La campagne
finie, son `θ` se relève et devient un candidat. Prévu sur un commit
révoqué, il ne passait pas `tools/verify.sh` (J-2026-12-02-Z) : la tâche
touche donc `.github/workflows/match.yml` (l'entrée `reglages_candidat`,
ADR-0043), sa documentation dans `tools/README.md` et le skill
`lancer-un-match`, B-0017 et le journal. Le verdict du match et la règle
de reprise de B-0017 viennent au relevé, au lot suivant. T-0031, prête aussi, sert JA-0008 et ne touche aucun de ces
fichiers : elle forme son propre lot, après celui-ci.

## Revues

### Passe 1 — 2026-12-02

Commits : 273bdb4..1979534

- Bloquant : une entrée `reglages_candidat` sur plusieurs lignes, le format du pilote, tronquée en silence à sa première ligne par `read -a`
- Ouvre : rien
