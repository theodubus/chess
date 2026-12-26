<!-- socle: couche=backlog zone=publique -->
# B-0122 — Garder le coup d'une itération interrompue, puis repousser l'échéance douce

> statut : fait · origine : J-2026-12-14-M · lu : backlog@c3b82055 · ref : J-2026-12-26-AW

Relevé de T-0063 (J-2026-12-14-J), ligne 42, écartée sur une raison
fausse et reprise sur la question de Théo (J-2026-12-14-M, C-0017). La
ligne visait `increaseDepth` : passé la moitié du temps, Stockfish 19
cesse d'approfondir et recherche la même profondeur. Ce mécanisme ne sert
que parce que Stockfish **garde le résultat d'une itération
interrompue** : seuls les coups de la racine entièrement cherchés mettent
à jour leur score, et le tri qui suit l'arrêt peut mettre en tête un coup
neuf (`sf_19`, `src/search.cpp`, la boucle d'approfondissement et
l'étape 19). Le moteur jette toute itération interrompue, un invariant
d'`AGENTS.md`, et n'entame plus d'itération au-delà de l'échéance douce,
0,44 budget, la dure tombant à 2,2 (C24, +44,64 ± 6,24 à `8+0,08`).
Garder le coup d'une itération interrompue permettrait d'entamer plus
tard, sans jeter le temps que C24 récupérait.

**Attendu**, inférence de confiance très faible : +0 à +10 Elo, la
technique et le recalage des échéances ensemble ; `increaseDepth` vient
en variante. **Coût** : ~40 à 80 lignes à la racine, des tests qui
gardent qu'un coup partiel n'est rendu que s'il a été entièrement
cherché, et un match : la pendule ne s'écrante pas au rejeu. Selon
C-0017, l'invariant se rouvre par la mesure, et une ADR le récrit s'il
tombe.

## Satisfait quand

- [x] la sonde d'allocation de C24 (`tools/attic/c24-sonde-allocation.patch`) remesure le temps jeté par les itérations interrompues sur la base d'aujourd'hui, l'attendu écrit avant (J-2026-12-23-AJ : 4,3 %)
- [x] le coup d'une itération interrompue, gardé s'il a été entièrement cherché, et l'échéance douce recalée : leur verdict à `8+0,08`, au journal (J-2026-12-26-AW ; la douce n'avait rien à rendre)
- [x] gagnant, l'invariant d'`AGENTS.md` récrit par une ADR ; perdant, l'idée close sur sa mesure
