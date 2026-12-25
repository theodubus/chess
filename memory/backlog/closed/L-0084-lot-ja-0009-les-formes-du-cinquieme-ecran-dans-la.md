<!-- socle: couche=backlog zone=publique -->
# L-0084 — Lot JA-0009 : les formes du cinquième écran dans la file, en un seul commit de mesure, et le coût du processus classé

> statut : fait · origine : J-2026-12-25-AW · après : T-0170, T-0153 · lu : backlog@aca36e82 · utilisation-début : 43 % @ 2026-12-25T15:50:00Z, 61 % @ 2026-12-28T02:00:00Z · ref : J-2026-12-25-AZ · utilisation-fin : 55 % @ 2026-12-25T15:50:00Z, 63 % @ 2026-12-28T02:00:00Z

T-0170 écrit `engine/src/search.rs`, sa rustine et `tools/file-des-matchs.toml` ; T-0153 n'écrit que la mémoire et un tableau de
`tools/references/`. Rien ne les lie que l'attente : T-0153 se fait pendant que l'écran et les vérifications tournent. Le moteur de `main` ne change
pas.

## Revues

### Passe 1 — 2026-12-25

Commits : 25b9d1f2..dff78d7e
- Ouvre : rien
