<!-- socle: couche=backlog zone=publique -->
# T-0222 — Jouer la campagne SPSA de quarante-quatre grandeurs sur la base des cinq gagnants, puis mesurer son θ

> statut : ouvert · origine : J-2027-01-02-F · besoin : B-0177 · lu : backlog@cc9b230d

Le moteur réglé est `e229676f`, révoqué, et son état `tools/spsa/elargie.txt` au même commit ; le protocole, l'attendu et la règle de fin : J-2027-01-02-F. Le skill `mener-une-campagne-spsa` en dit la procédure.

Elle part dès que les douze jobs du retrait de la fuite sont finis : `spsa.yml` sur `main`, `commit` ce SHA entier, `etat` ce fichier, `manches=20`, `jobs=12`, `paires=200`, `cadence=8+0.08` ; `places = 4` dans la file pendant ce temps.

## Fait quand

- [x] le moteur réglé commité puis révoqué, à l'arbre identique, et l'entrée du journal écrite avant le premier job (`e229676f`, J-2027-01-02-F)
- [ ] l'essai de chaîne, puis les vingt manches, relevées au journal avec leur coût
- [ ] le match du `θ` et son contrôle à `60+0,6`, leurs verdicts au journal
- [ ] le `θ` entré dans `main`, ou la raison écrite de ne pas l'entrer
