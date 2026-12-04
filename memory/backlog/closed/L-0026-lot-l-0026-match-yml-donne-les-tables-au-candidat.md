<!-- socle: couche=backlog zone=publique -->
# L-0026 — Lot L-0026 : match.yml donne les tables au candidat, la chaîne partagée avec classes.yml (T-0041)

> statut : fait · origine : J-2026-12-04-V · après : L-0025, T-0041 · lu : backlog@f3f52ea0 · utilisation-début : 15 %, 34 % · ref : ce commit · utilisation-fin : 37 %, 37 %

Une seule tâche, la seule prête : T-0041, qui prépare le match du
sondage Syzygy (T-0043) sans toucher au moteur. Elle touche les
workflows de mesure — `.github/workflows/match.yml`, son entrée
`tables_candidat`, son refus avant de jouer, et
`.github/workflows/classes.yml`, dont la chaîne des tables passe dans
un script neuf, `tools/tables-syzygy.sh`, que les deux emploient — et
`tools/README.md`. Elle se prouve par trois essais sur les runners : le
refus d'un candidat sans `SyzygyPath` (`main`, la révocation), un match
court de `18d13ba` avec les tables contre lui-même sans, et un job de
`classes.yml` qui rend sa ligne des tables d'avant le changement.
T-0042, puis T-0043, suivent, sur `18d13ba`.

## Revues

### Passe 1 — 2026-12-04

Commits : 563e136..732377d

- Bloquant : `outil()` de `tools/tables-syzygy.sh` effaçait sans garde tout dossier `TABLES_OUTIL` qui n'était pas un clone à `TB_SHA` — rangé « pour le backlog » par le relecteur, reclassé bloquant : il perd des données
- Ouvre : rien
