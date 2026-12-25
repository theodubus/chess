<!-- socle: couche=backlog zone=publique -->
# T-0168 — ProbCut adopté : deux tests qui tiennent trois de ses décisions, un commentaire juste, et sa ligne morte retirée, avant le balayage de mutation

> statut : fait · origine : J-2026-12-25-AM · besoin : B-0029 · lu : backlog@009ae562 · ref : J-2026-12-25-BP

La revue de L-0082 a écrit 42 mutations de `prob_cut` à la main : trois survivent, et deux changent l'arbre au réseau. Le plafond de `search.rs`
est à 48 survivants, et un même enchaînement a déjà cassé le cliquet (issue #436). **ProbCut est adopté** (J-2026-12-25-BN) et
entre avec le groupe de T-0177 : ces lignes s'écrivent dans sa rustine, `tools/attic/t0154-probcut.patch`, avant la composition.

- l'échelle du réseau dans le seuil d'échange, `(raised - eval) * 100 / self.scaled_margin(100)` : un test avec un réseau, sur le modèle de
  `les_marges_suivent_l_echelle_de_l_evaluation_qui_joue` ;
- le type de nœud passé à l'enfant, `!node.cut_node` ;
- un mat trouvé à profondeur réduite n'est pas rendu : aucun test ne le tient ;
- le commentaire de `prob_cut` prête à la marge 180 les 0,18 % de coupures contredites, mesurés à 241 ; la ligne `self.pv.clear(ply)` est sans
  effet, son commentaire faux.

L'arbre ne bouge pas : ni match, ni nouvelle référence du banc.

## Fait quand

- [x] un test échoue pour chacune des trois premières lignes changée, et passe sur le code
- [x] le commentaire dit la marge à laquelle ses dégâts sont mesurés, et la ligne sans effet est partie, au même nombre de nœuds
