<!-- socle: couche=backlog zone=publique -->
# T-0082 — Mesurer n10r16h512l contre N10r16h512 à temps égal : le candidat au code de main, sa sonde des marges, le match de B-0021

> statut : fait · origine : J-2026-12-18-G · besoin : B-0021 · après : T-0085 · lu : backlog@d1819456 · ref : J-2026-12-18-Y

Les deux dernières cases de B-0021 : le réseau à couches mesuré contre
le réseau qui joue, à temps égal, et son embarquement si la borne basse
passe zéro. Aucune tâche ne les portait ; T-0081, le match à temps
compensé (D-0086), se lit avec celui-ci et dit ce que l'issue décide
pour l'axe. Les deux réseaux ont appris les mêmes données, les 16,81 G
positions de C4, en 800 superlots (J-2026-12-17-O) : la seule
différence est l'architecture, la base qu'exige une architecture neuve
(skill `preparer-une-seance`).

Le chemin, skill `embarquer-un-reseau` : le candidat par
`tools/candidat-reseau.py` (`couches=16x32`, T-0075), le réseau
requantifié de `reseaux/` (ADR-0048, J-2026-12-17-U), sa table
`CONFRONTATION` recopiée de sa confrontation ; au code de `main` au bit
près, `ARCH` en plus ; commité puis révoqué d'un seul push, fusionné en
`merge`. Avant le match : la sonde des marges (skill
`sonder-les-marges`), les deux binaires jouant chacun son réseau ; le
crible de mutation, le code d'`engine/` changeant avec le réseau.
Puis le match à `8+0,08` (skill `lancer-un-match`), qui partage le
plafond de seize travaux avec les vagues de B-0024 (D-0004).

## Fait quand

- [x] le candidat commité puis révoqué, fusionné en `merge` ; ses tests `nnue` en release verts, la confrontation recopiée et dite au journal (J-2026-12-18-L : `141d085`, révoqué par `63c0380` ; la pull request 412 fusionnée en `merge` par Théo, J-2026-12-18-V)
- [x] sa sonde des marges au journal, et le facteur qu'il porte (J-2026-12-18-M : 2,85)
- [x] le crible de mutation sur le candidat, sa prédiction écrite avant, au journal — **sans objet** : il ne passait qu'après le verdict, si le candidat gagnait (J-2026-12-18-Q) ; perdant, son code n'entre pas dans `main` (J-2026-12-18-Y)
- [x] le match à `8+0,08` contre le réseau qui joue, l'attendu, le critère et la puissance écrits avant ; le verdict au journal (skill `rendre-un-verdict`), lu avec celui de T-0081, et B-0021 suivi : embarqué si la borne basse est au-dessus de zéro (J-2026-12-18-T ; J-2026-12-18-Y : −65,92 ± 4,73 sur 5 600 parties, chaque job sous zéro — non embarqué)
