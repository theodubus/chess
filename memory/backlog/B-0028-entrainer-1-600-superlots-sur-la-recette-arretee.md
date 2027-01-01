<!-- socle: couche=backlog zone=publique -->
# B-0028 — Entraîner 1 600 superlots sur la recette arrêtée

> statut : ouvert · origine : J-2026-11-12-B · après : B-0012, B-0013, B-0014, B-0044, B-0017, B-0018, B-0020, B-0021, B-0023, B-0053, B-0117 · lu : backlog@c7faa9f7

Doubler les passes payait encore +5,43 ± 3,34 de 400 à 800 superlots. Le
doublement suivant se mesure en dernier, sur la recette arrêtée :
l'optimum des passes bouge avec le volume et l'architecture. « Arrêtée »
veut dire ici : le jalon de l'architecture et des données est clos.

**Proposé trop tôt le 24 déc.** (D-0113), puis remis en dernier sur l'objection de Théo (J-2026-12-24-BC) : l'entraînement long peut se
faire n'importe quand, il apprend peu de ce que doit être le réseau, et il renchérit la recherche, tout candidat suivant devant s'entraîner
aussi longtemps pour se comparer à lui. Il vient donc sur l'architecture arrêtée. Ce qui le rapprocherait : une pente des passes
forte, que la séance de recherche mesure à moindre coût (T-0157). Attendu inchangé : +2 à +10 Elo, le point vers +5, confiance faible.

**La forme, le 29 déc.** : 768 unités (J-2026-12-27-AE), huit seaux de sortie (J-2026-12-28-B), sans couches (J-2026-12-29-I) ; les menaces, selon le verdict de T-0201.

**Le 30 déc., les menaces y entrent** (J-2026-12-30-K) : 384 unités avec elles battent 512 sans, de +11,63 ± 2,80. Deux écarts contre une même base ne se soustrayant pas, un match direct contre n10r16h768g400 le confirme, +3,33 ± 2,76 (J-2026-12-31-J) ; la largeur à menaces se cherche d'abord (T-0211).

**Son rang, le 30 déc.** (D-0138) : après les essais courts qui peuvent encore changer la recette, le mélange avec Leela d'abord (T-0208) ; sur le gagnant de menaces à 384 unités, du large et de menaces à 512.

**Ce que le plan ne dira pas, le 30 déc.**, sur une question de Théo : les finalistes ont 400 superlots, donc le match du réseau long rendra 400 contre 1 600, pas 800 contre 1 600. Un point de sauvegarde à 800 n'y répond pas : le pas y est encore haut, alors qu'une recette à 800 l'a fini. **Retenu par Théo** (D-0139) : entraîner d'abord 800 superlots, puis 1 600, chacun contre le précédent à `8+0,08`, douze jobs. Cela coûte la moitié de carte en plus, donne un réseau à embarquer entre les deux, et permet de s'arrêter si 800 ne paie pas.

**La largeur est tranchée, le 1er janv.** : 384 unités, 512 rendant 0,00 ± 5,29 à `60+0,6` (J-2027-01-01-A).

**Ce qui reste avant lui, le 31 déc.** : la table de J-2026-12-31-Q. Le mélange et les seaux par dames, sûrs ; les paires de pions, 768 unités et le réglage fin, selon ce que les premiers rendent.

## Satisfait quand

- [ ] le gagnant est entraîné à 800 superlots et mesuré contre le même à 400
- [ ] un réseau à 1 600 superlots est entraîné sur l'architecture embarquée et mesuré contre elle, à 800
- [ ] le verdict est écrit ; embarqué si sa borne basse est au-dessus de zéro
