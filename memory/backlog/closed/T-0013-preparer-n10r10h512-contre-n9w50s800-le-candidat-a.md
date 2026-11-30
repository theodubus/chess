<!-- socle: couche=backlog zone=publique -->
# T-0013 — Préparer N10r10h512 contre N9w50s800 : le candidat au code du jour, la sonde des marges, les nœuds par seconde au rejeu, le crible de mutation

> statut : fait · origine : J-2026-11-29-D · besoin : B-0013 · après : T-0010 · lu : backlog@1a2398b5 · ref : J-2026-11-30-A

Le premier pas du skill `embarquer-un-reseau` pour N10r10h512, que le
verdict de B-0012 a désigné (J-2026-11-29-D). Le candidat `059c419` est
au code du 28 nov. : s'il diffère de `main` hors de `engine/src/nnue.rs`,
il se recommite sur `main` par `tools/candidat-reseau.py` avec
`largeur=512 seaux=10`, les tests `nnue` en release passés, puis révoqué
aussitôt, fusionné en `merge`. Puis, avant le match : la sonde des
marges (skill `sonder-les-marges`), qui dit s'il joue au facteur de
`main` ou au sien ; ses nœuds par seconde au rejeu contre N9w50s800
(skill `mesurer-l-inference`, `--nps`), 512 unités contre 256 ; le
crible de mutation sur le candidat (`mutation.yml`, entrée `commit`),
le code d'`engine/` changeant avec la largeur et les seaux, sa
prédiction écrite avant.

## Fait quand

- [x] le candidat est au code de `main` au bit près hors de `engine/src/nnue.rs` (et du facteur, s'il porte le sien), révoqué aussitôt, ses tests `nnue` en release passés (J-2026-11-29-G)
- [x] son facteur des marges est mesuré par la sonde et écrit au journal (J-2026-11-29-G : le facteur de `main`, 2,85)
- [x] ses nœuds par seconde au rejeu contre N9w50s800 sont au journal (J-2026-11-29-G : × 0,806)
- [x] le crible de mutation sur le candidat est relevé contre sa prédiction écrite avant (J-2026-11-30-A : 161, chaque fichier à son plafond, comme prédit)
