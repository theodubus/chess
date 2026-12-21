<!-- socle: couche=backlog zone=publique -->
# B-0121 — Corriger le pat manqué par la quiescence, aux conditions de Stockfish 19

> statut : fait · origine : J-2026-12-14-M · lu : backlog@c3b82055 · ref : J-2026-12-21-AK

Relevé de T-0063 (J-2026-12-14-J), ligne 41, écartée comme rare, reprise
sur la question de Théo (J-2026-12-14-M). La quiescence du moteur, hors
échec, ne voit jamais un pat : sans capture, elle rend l'évaluation
statique (`stand pat`), quand `negamax` rend la nulle. Une position où
l'adversaire vient de prendre notre dernière pièce et où nous n'avons plus
de coup vaut donc une défaite à l'horizon, au lieu de la nulle. Stockfish
19 (`sf_19`, commit `edb0d9db6731`, `src/search.cpp`, étape 9 de
`qsearch`) teste le pat sous quatre conditions bon marché : aucune avance
de pion d'une case possible, aucune pièce hors pions et roi pour le camp
au trait, le dernier coup a pris une pièce (cavalier ou plus), et aucun
coup légal.

**Attendu** : un correctif de règle, rare par construction, dont l'effet
en Elo est trop petit pour un match (F-0014). Sa preuve est celle d'un
correctif de règle (« Ce qui compte comme preuve ») : des tests qui
échouent sur l'ancien code, le mécanisme compté en régime réel (ses
dégâts, pas ses nœuds), un match dont le critère est écrit avant. Voisin
de F-0013 (la nulle par règle, aussi absente de la quiescence) sans être
le même mécanisme. **Coût** : ~15 lignes et leurs tests, des positions
exécutées avant d'entrer.

## Satisfait quand

- [x] des tests qui échouent sur l'ancien code et passent sur le nouveau, chacun avec son témoin (`23e334b`, J-2026-12-21-W)
- [x] les pats manqués comptés sur un journal de parties, avec ce qu'ils changent au coup rendu (J-2026-12-21-X)
- [x] un match à `8+0,08`, son critère écrit avant : entré sauf si la borne haute est sous zéro (J-2026-12-21-AK)
