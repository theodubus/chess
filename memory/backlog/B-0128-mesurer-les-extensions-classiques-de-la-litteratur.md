<!-- socle: couche=backlog zone=publique -->
# B-0128 — Mesurer les extensions classiques de la littérature : menace de mat, réponse unique, reprise, pion passé

> statut : ouvert · origine : J-2026-12-14-P · lu : backlog@56847829 · réserve : relevé de T-0064 (J-2026-12-14-P) : marges de 0 à +3, la plupart absorbées par l'extension singulière et la LMR dans les moteurs de tête ; déclencheur : la clôture de B-0114, le dernier besoin de JA-0009, où elles passent à l'écran · trié : L-0056

Relevé de T-0064 (J-2026-12-14-P), en réserve. Le Chess Programming Wiki
(page « Extensions », lue le 14 déc. 2026) range neuf familles
d'extensions ; le moteur n'a que la singulière, l'échec ayant été
mesuré (C18). Jamais essayées ici :

- **sur menace de mat** : le coup nul rend un score de mat contre nous ;
- **sur réponse unique** : un seul coup légal, en échec ;
- **sur reprise** : prise sur la case de la dernière prise ; Reckless
  l'a eue (`8d37736`, « 6.41 +- 3.34 » à `8.0+0.08s`), puis retirée
  cinq mois plus tard sans perte (`fafb949`, « -0.06 +- 1.07 ») ;
- **sur pion passé** au septième rang, dont le wiki dit l'effet faible
  quand l'évaluation sait les pions passés ;
- **de Botvinnik-Markoff** : deux réfutations du coup nul par le même
  coup.

**Attendu**, inférence de confiance faible : 0 à +3 Elo chacune ; dans
les moteurs de tête, la singulière et la LMR les ont absorbées.
**Coût** : ~5 à 20 lignes chacune ; l'écran d'abord (skill
`passer-a-l-ecran`), qui compte leurs nœuds et leurs dégâts.

## Satisfait quand

- [ ] les cinq extensions passées à l'écran, l'attendu de chacune écrit avant
- [ ] celle que l'écran désigne : son verdict à `8+0,08`, au journal ; aucune, le besoin se clôt sur l'écran
