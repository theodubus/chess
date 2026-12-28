<!-- socle: couche=backlog zone=publique -->
# B-0171 — Rejouer les seize seaux de sortie avec un premier seau vivant, sans entraînement : les poids du deuxième recopiés dans le premier

> statut : ouvert · origine : J-2026-12-28-B · lu : backlog@1773fec8 · réserve : Son attendu est autour de zéro et la file porte plus de trois jours de matchs (J-2026-12-27-M). Déclencheur : la file sous un jour de matchs, ou un entraînement dont on voudrait changer les seaux de sortie. · priorité : basse · trié : L-0100

Le réseau à seize seaux de sortie, n10r16h512s16g400, a perdu 9,68 ± 2,70 Elo contre sa base (J-2026-12-28-B). Son premier seau, deux et trois pièces, est resté nul : `viriformat` écarte par défaut les positions de moins de quatre pièces. Il évalue donc à zéro
roi et tour contre roi. Le match mêle deux effets, le nombre de seaux et ce seau mort.

**Le séparer ne demande aucun entraînement** : dans le fichier du réseau, recopier les 1 024 poids et le biais du deuxième seau, quatre et cinq pièces, dans le premier. Puis le même match, douze jobs à `8+0,08`, contre la même base.

**Attendu**, confiance faible : −4 à +4, le point vers 0. **Ce qu'il change** : la ligne des seaux de sortie de F-0009, et la forme d'un entraînement futur.

**À savoir pour tout réseau** : un seau de sortie qui ne couvre que deux ou trois pièces n'apprend rien. À huit seaux, le premier va de deux à cinq pièces, et le défaut n'existe pas.

## Satisfait quand

- [ ] le même réseau, son premier seau repris du deuxième, mesuré contre sa base à `8+0,08`, l'attendu et le critère écrits avant
