<!-- socle: couche=backlog zone=publique -->
# B-0149 — Rejouer à 60+0,6 le contrôle de chaque réseau embarqué : le moteur du jour contre N10r10h512, le dernier contrôlé

> statut : fait · origine : J-2026-12-22-U · lu : backlog@3a54c19c · ref : J-2026-12-23-A

Troisième suggestion de la deuxième revue de cap, retenue par Théo
(D-0100). D-0004 veut, à chaque réseau embarqué, un match à `60+0,6`
contre le moteur du jalon d'avant, en plus de la série de force. Il n'a
été joué qu'une fois, le 30 nov., pour N10r10h512 (T-0018, `db60b1d`) ;
ni N10r16h512 ni n10r16h512e ne l'ont eu, et le skill
`embarquer-un-reseau` n'en parle pas.

**Le match** : le moteur du jour contre `db60b1d`, `60+0,6`, quatre jobs
de 330 parties, comme T-0018. Depuis, chaque verdict en Elo est à
`8+0,08`, deux campagnes de réglage comprises, alors que C-0019@4263f5d2 vise
toutes les cadences. **Quand** : une fois rendus le verdict du `θ` de
T-0098 et celui de T-0099, à côté de la série de B-0145, pour mesurer le
moteur tel qu'il jouera.

**Attendu**, une somme de verdicts et non une mesure : ~+37 à +41 Elo à
`8+0,08`, ± 8 à cette longueur ; l'attendu et le critère à `60+0,6`
s'écrivent avant de lancer.

## Satisfait quand

- [x] le moteur du jour a son match à `60+0,6` contre `db60b1d`, au journal, à côté de la somme de ses verdicts à `8+0,08` : J-2026-12-23-A
- [x] le skill `embarquer-un-reseau` porte ce contrôle, pour chaque réseau suivant
