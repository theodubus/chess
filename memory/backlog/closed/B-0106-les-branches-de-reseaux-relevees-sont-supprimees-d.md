<!-- socle: couche=backlog zone=publique -->
# B-0106 — Les branches de réseaux relevées sont supprimées (D-0073)

> statut : fait · origine : J-2026-12-14-C · lu : backlog@8c23395a · réserve : une action que le jeton de session ne peut faire, réservée à Théo, sans lot de l'agent · trié : L-0034 · ref : J-2026-12-14-Q

D-0073 (Théo, 14 déc.) : une branche `reseau/…` se signale à Théo pour
suppression une fois sa séance relevée, chacun des fichiers qu'elle
ajoute sur `main` à l'identique, et sa provenance au journal. Le socle
ne la propose pas, ses commits n'étant pas dans `main`, et le jeton de
session ne supprime pas de branche (ADR-0033) : sans entrée au
backlog, le signal ne vivait qu'au journal, et l'état disait « rien »
(la revue de L-0034, J-2026-12-14-C ; le défaut que Théo avait relevé,
J-2026-12-14-A).

## Satisfait quand

- [x] chaque branche `reseau/…` qui remplit les trois conditions de D-0073 est absente de l'origine, constaté par `git ls-remote --heads origin`
