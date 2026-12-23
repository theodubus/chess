<!-- socle: couche=backlog zone=publique -->
# T-0138 — Porter la règle en deux temps d'ADR-0054 dans les skills de match et de verdict, et la faire rendre par l'outil de mise en commun

> statut : fait · origine : J-2026-12-23-BF · besoin : B-0155 · lu : backlog@198989c6 · ref : J-2026-12-23-BG

`tools/mettre-en-commun.sh` imprime, sur demande, le regard et sa décision, les seuils d'ADR-0054 tenus
en un seul endroit : une option qui dit le regard, un ou deux, et le refus d'un nombre de jobs qui
n'est pas celui du regard. Puis `lancer-un-match` et `rendre-un-verdict` renvoient à elle, et la ligne
« ce changement vaut la peine d'être mesuré » d'`AGENTS.md` se relit. **Avant le premier des neuf
verdicts**, celui de T-0118.

## Fait quand

- [x] `tools/mettre-en-commun-test.sh` : les trois issues du premier regard, les deux du second, chaque seuil de part et d'autre, et le refus d'un troisième regard
- [x] les deux skills et `AGENTS.md` disent la règle par renvoi à ADR-0054, sans l'ancienne clause
