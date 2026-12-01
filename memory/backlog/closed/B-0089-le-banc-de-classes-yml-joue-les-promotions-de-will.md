<!-- socle: couche=backlog zone=publique -->
# B-0089 — Le banc de classes.yml joue les promotions de Willow telles qu'il les veut

> statut : fait · origine : J-2026-12-01-C · lu : backlog@98b26b0b · ref : ce commit

Willow 4.0 écrit la pièce de promotion en majuscule (`bestmove b7b8Q`) ;
UCI la veut en minuscule, et fastchess compte ce coup pour illégal : la
partie est perdue par Willow (run 46540085975, partie 4, première vague
de T-0021). Le biais ne joue que dans un sens, en notre faveur, et le
plus souvent sur une partie que la promotion décide pour Willow : une
série contre lui ne se lit pas tant qu'il dure. La CCRL, qui l'a noté,
l'arbitre par des interfaces qui acceptent cette écriture.

**La spécification** : Willow joue derrière un filtre qui ne change que
l'écriture de ses coups, pas ses décisions ; et chaque adversaire, à sa
construction, doit rendre une promotion en notation UCI sur une position
où elle est le coup à jouer, sans quoi le job échoue avant de jouer.

## Satisfait quand

- [x] une série contre Willow n'a plus de partie perdue sur une promotion en majuscule — cinq jobs, 79 parties finies, aucune perdue sur un coup illégal (J-2026-12-01-R)
- [x] un adversaire qui écrirait sa promotion autrement qu'UCI fait échouer son job avant la première partie — le contrôle de promotion de T-0022, qui refuse le témoin sans filtre, passé par les huit adversaires (J-2026-12-01-E)
