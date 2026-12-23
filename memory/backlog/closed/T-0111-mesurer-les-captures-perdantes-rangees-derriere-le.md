<!-- socle: couche=backlog zone=publique -->
# T-0111 — Mesurer les captures perdantes rangées derrière les killers, une fois l'accord de Théo donné sur le test d'ordre du sélecteur

> statut : fait · origine : J-2026-12-22-AS · besoin : B-0097 · lu : backlog@8fbd3ad9 · ref : J-2026-12-23-O

`perd-killers`, la C19 rejugée : une capture que l'échange statique dit
perdante passe derrière les killers, devant les tranquilles. À l'écran,
× 0,959 de l'arbre seule et × 0,975 dans le groupe ; la part des coupures au
premier coup passe de 79,7 à 85,3 % (J-2026-12-22-AS). L'écrire au fil du
sélecteur, l'échange calculé quand la capture sort, sans allocation.

**Le test qui affirme le contraire** :
`les_etages_rendent_leurs_coups_dans_lordre` exige qu'aucune capture ne
suive un killer ; il se récrit avec l'accord de Théo, donné (D-0102). **L'invariant** : le
`break` de l'élagage par compte ne saute jamais une capture. Les deux
killers sortent avant les perdantes, et le compte ne se déclenche pas si
tôt ; un test doit le garder, pas ce raisonnement.

**L'attendu** : 0 à +5 Elo à 80 %, confiance faible ; **le critère**, celui
d'une technique ajoutée, borne basse « A LIRE » au-dessus de zéro, aucun job
ne le contredisant. Les deux se relisent contre le `main` qui suit le verdict
de T-0110. À ± 2,6 sur douze jobs, 2,5 % d'arbre ne se
verraient pas seuls : c'est l'ordre qui doit payer.

**Le candidat est écrit**, `tools/attic/t0111-captures-perdantes.patch`, son
arbre vérifié (J-2026-12-22-BQ) ; il reste à le commiter, le révoquer et le
mesurer. Sur la base du jour, seul : × 0,957 de l'arbre, la première coupure à
85,1 % contre 79,4 % (J-2026-12-22-BP).

## Fait quand

- [x] l'accord de Théo sur le test, puis le candidat commité et révoqué, ses tests, son arbre celui de sa variante au rejeu
- [x] son verdict à `8+0,08`, l'attendu et le critère écrits avant ; la ligne de C19 à l'attic le dit : +7,36 ± 2,62, entré (J-2026-12-23-O)
