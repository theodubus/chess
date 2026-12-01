<!-- socle: couche=backlog zone=publique -->
# L-0013 — Les tables de finales dans le banc de classes.yml, et l'étalonnage Texel contre akimbo sans elles et avec (B-0092)

> statut : fait · origine : J-2026-12-01-M · après : L-0012, T-0023 · lu : backlog@2a587a6d · utilisation-début : 1 %, 27 % · ref : ce commit · utilisation-fin : 25 %, 35 %

Une seule tâche de B-0092 (JA-0002), T-0023 : les tables Syzygy à 3, 4
et 5 pièces dans `.github/workflows/classes.yml`, leurs empreintes
vérifiées contre la liste publiée par leur auteur, gardées dans le cache
de GitHub et données à chaque moteur qui déclare `SyzygyPath`, une
entrée pour jouer sans ; sa documentation dans `tools/README.md` ; un
essai de la chaîne (`tbhits`) ; puis l'étalonnage Texel contre akimbo,
sans les tables et avec, l'attendu écrit avant (D-0049, D-0050). Formé
le 1er déc. pendant que la série Willow de L-0011 joue, par la session
programmée. Son `après` nomme L-0012, le dernier lot clos, et non
L-0011, encore en cours, dont il ne dépend pas.

## Revues

### Passe 1 — 2026-12-01

Commits : 43b209cf..62baa3b7

- Bloquant : les deux refus du banc des tables (tbcheck, sonde tbhits) posés sans modèle de menace ; écrit après le code dans B-0092
- Ouvre : rien
