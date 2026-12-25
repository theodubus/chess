<!-- socle: couche=backlog zone=publique -->
# T-0151 — Rejouer à 60+0,6 le contrôle du moteur qui joue n10r16h512g contre 73e0398

> statut : fait · origine : J-2026-12-24-AX · besoin : B-0148 · lu : backlog@3980583e · ref : ce commit

Le contrôle à `60+0,6` de chaque réseau embarqué (D-0004, skill `embarquer-un-reseau`) : le moteur au réseau n10r16h512g contre
`73e0398908873f9abebc992408b06d49f4a47b6d`, le dernier contrôlé à cette cadence (J-2026-12-23-A), quatre jobs de 330 parties. Il dit si
ce qui est entré à `8+0,08` depuis tient à cadence longue ; ce n'est pas un verdict de fusion.

## Fait quand

- [x] l'attendu, le critère et la puissance écrits avant de lancer (J-2026-12-24-AY)
- [x] le match relevé (skill `rendre-un-verdict`), son Elo à côté de la somme des verdicts à `8+0,08`, et F-0007 le dit (J-2026-12-25-N)
