<!-- socle: couche=backlog zone=publique -->
# T-0100 — Compter les groupes de jobs mis en commun depuis septembre, leurs p d'homogénéité, et ce que leur dispersion fait aux ± des verdicts

> statut : fait · origine : J-2026-12-22-I · besoin : B-0074 · lu : backlog@a18c1368 · ref : J-2026-12-22-J

Le déclencheur de B-0074 est tombé : `tools/mettre-en-commun.sh` a
refusé les quatre jobs de T-0097 (p = 0,010), et les huit jobs de T-0095
et T-0097 se dispersent plus qu'un seul effet ne le permet
(J-2026-12-22-I). Relever au journal chaque groupe de jobs à longueur
fixe du même candidat contre la même base, leurs `Ptnml(0-2)`, et
calculer pour chacun le χ² de ses jobs autour de leur moyenne ; la
somme des χ² sur la somme des degrés de liberté dit la dispersion
réelle par job contre celle que chaque ± suppose. Sans runner.

**Ce que ça décide** : si le rapport dépasse un de façon démontrée,
chaque ± mis en commun s'élargit de sa racine, et la règle de lecture
des verdicts change avant le match du `θ` de T-0098 et celui de T-0099.

## Fait quand

- [x] chaque groupe relevé, son χ² et son p, dans un fichier que le journal nomme
- [x] le rapport de dispersion et son intervalle, confrontés à un seul effet, et par modèle de runner
- [x] si l'écart est démontré, la règle de lecture corrigée dans `tools/mettre-en-commun.sh` et le skill `rendre-un-verdict` ; sinon B-0074 clos sur ce constat
