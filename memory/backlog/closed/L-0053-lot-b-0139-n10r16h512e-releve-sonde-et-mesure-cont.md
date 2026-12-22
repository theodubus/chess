<!-- socle: couche=backlog zone=publique -->
# L-0053 — Lot B-0139 : n10r16h512e relevé, sondé et mesuré contre le réseau qui joue à 8+0,08

> statut : fait · origine : J-2026-12-21-C · après : T-0084 · lu : backlog@703d6030 · utilisation-début : 2 % @ 2026-12-21T17:30:00Z, 5 % @ 2026-12-28T02:00:00Z · ref : J-2026-12-21-AE · utilisation-fin : 10 % @ 2026-12-22T01:30:00Z, 12 % @ 2026-12-28T14:00:00Z

T-0084 seule, le dernier pas de B-0139 dans JA-0004 : le réseau que la
séance de Théo a poussé sur `reseau/b139` (J-2026-12-21-A), N10r16h512
refait à la recette en étapes. Le relevé dans les attendus de la séance
(skill `preparer-une-seance`, point 4), ses fichiers intégrés sous
`reseaux/` ; le candidat par `tools/candidat-reseau.py`, commité puis
révoqué (skill `embarquer-un-reseau`) ; la sonde des marges dans le
conteneur (skill `sonder-les-marges`) ; le match à `8+0,08` sur les
runners, son attendu, son critère et sa puissance écrits avant (skill
`lancer-un-match`), puis son verdict (skill `rendre-un-verdict`). Il
touche `reseaux/`, `engine/src/nnue.rs` sur le commit révoqué, le
journal et le chantier actif. Le match dure des heures : la session
passe la main pendant qu'il tourne.
