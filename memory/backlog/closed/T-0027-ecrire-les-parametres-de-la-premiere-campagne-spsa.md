<!-- socle: couche=backlog zone=publique -->
# T-0027 — Écrire les paramètres de la première campagne SPSA, leurs plages, sa cadence et son budget, avant de lancer

> statut : fait · origine : J-2026-12-02-H · besoin : B-0017 · lu : backlog@1ea9543b · ref : J-2026-12-02-I

Un commit, sans job : la préparation que D-0052 met avant le lancement.
Les paramètres de la campagne, chacun avec sa valeur sur `main`, sa
plage, son pas de perturbation et sa raison, selon « Les règles de la
campagne » de B-0017 (une grandeur étroite s'exprime en fraction ou
reste aux matchs ; `NETWORK_MARGIN_PERCENT` figé) et les réglages ouverts
de F-0009 et F-0010 ; la cadence, justifiée contre ADR-0029 ; le budget
en parties et en heures de runner, tiré de F-0016 ; la règle de fin et
l'attendu, écrits avant. L'état de l'outillage relu d'abord :
`.github/workflows/spsa.yml`, `tools/src/bin/spsa.rs`, `tools/spsa/n19.txt`
et `tools/README.md`, « Régler par SPSA ». Le commentaire de `reglage!`
(`engine/src/search.rs`), qui nomme encore le pilote par son ancien nom en
Python, se corrige dans ce commit.

## Fait quand

- [x] chaque paramètre de la campagne a sa valeur de départ, sa plage, son pas et sa raison, écrits avant le lancement, dans le fichier d'état que lit `spsa.yml`
- [x] la cadence, le budget en parties et en heures de runner, la règle de fin et l'attendu sont au journal avant le lancement
- [x] le commentaire de `reglage!` nomme `tools/src/bin/spsa.rs`
