<!-- socle: couche=backlog zone=publique -->
# L-0054 — Lot B-0121 et B-0108 : la quiescence, son pat et sa table, pendant le match de L-0053

> statut : fait · origine : J-2026-12-21-V · après : T-0092, T-0093 · lu : backlog@202ea4b1 · utilisation-début : 1 % @ 2026-12-21T20:30:00Z, 0 % @ 2026-12-28T14:00:00Z · ref : J-2026-12-21-AK · utilisation-fin : 27 % @ 2026-12-22T01:30:00Z, 14 % @ 2026-12-28T14:00:00Z

Le premier lot de la règle d'allocation de JA-0009 (D-0093), lancé
pendant le match de n10r16h512e (L-0053). Ses deux tâches touchent la
même fonction, `quiescence` dans `engine/src/search.rs`, et ses tests :
T-0092 le pat qu'elle manque (B-0121), puis T-0093 l'écran de la table
de transposition et de l'esquive en échec (B-0108). Chacune change
l'arbre : la référence du banc et le plafond de mutation se relisent,
et chacune se mesure par son propre match. T-0092 d'abord, la plus
petite, dont le match peut partir pendant que l'écran se mène.

## Revues

### Passe 1 — 2026-12-21

Commits : fcfef79..f9d3d65

Relue par l'agent sur le dossier court (moins de 150 lignes de code et de tests) : aucun constat.

- Ouvre : rien
