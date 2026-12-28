<!-- socle: couche=backlog zone=publique -->
# T-0198 — Porter la file des matchs sur la base du θ et la ranger par gain attendu par job, les formes de T-0152 derrière

> statut : fait · origine : J-2026-12-28-U · besoin : B-0160 · lu : backlog@f53b9c42 · ref : J-2026-12-28-AA

Retenu par Théo (D-0133), à mener en premier. Les 54 matchs pas commencés de la file jouent contre un moteur d'avant le `θ`, entré le 28 déc. : ~584 jobs, près de quatre jours à seize places, dont une vingtaine modulent une grandeur que le `θ` a déplacée d'un pas ou plus.

**Le report**, sur le `main` du jour, sans attendre T-0189. Par `git merge-tree`, les blocs en conflit de `engine/src/search.rs`, par commit candidat :
- à reprendre : `be8434ca` (T-0171) 9, `b56dfd83` (T-0172) 7, `14b56b66` (T-0186) 6, `42c1c5ba` (T-0180) 4, `dff78d7e` (T-0152) 3, `044c2cff` (T-0148, la table au bord des cinquante coups) 1 ;
- sans conflit : T-0178, T-0137, T-0125, T-0188 et la nulle oscillante, déjà commencée. Sans conflit ne dit pas sans effet : la forme se vérifie de même.

**Ce qui se vérifie, forme par forme** : éteinte, `main` au nœud près ; allumée, un arbre qui diffère. **Les cinq `LMR_NOTE_OFFSET`** (quatre de T-0186, un de T-0172) se recalent sur la réduction moyenne d'aujourd'hui, tous les plis retirés comptés, et pas ceux de la seule LMR (J-2026-12-28-N).

**L'ordre** : le gain attendu par job, d'après les attendus déjà au journal, le calcul de la revue relancé (J-2026-12-28-R) ; T-0152 derrière toute la file (D-0114). Un match déjà commencé finit sur sa base. **Tant que le report n'est pas fait**, les runners ne se vident pas : les formes sans conflit et les mieux rangées passent devant.

## Fait quand

- [x] chaque match pas commencé pointe un commit qui porte le `θ`, ou sa raison d'y échapper est au journal
- [x] éteinte, chaque forme rend `main` au nœud près ; allumée, un autre arbre ; les cinq décalages recalés (J-2026-12-28-AA)
- [x] la file rangée par gain attendu par job, le tableau au journal
