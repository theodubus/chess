<!-- socle: couche=backlog zone=publique -->
# JA-0009 — Les verdicts d'hier sont rejugés sur la base d'aujourd'hui

> statut : ouvert · rang : 1 · origine : J-2026-12-02-Q · lu : backlog@8ef7e294 · après : JA-0003, B-0098, B-0119, B-0120, B-0121, B-0097, B-0074, B-0108, B-0054, B-0122, B-0111, B-0116, B-0109, B-0110, B-0112, B-0124, B-0113, B-0125, B-0126, B-0127, B-0115, B-0114, B-0147, B-0152, B-0153, B-0154, B-0155, B-0033, B-0158, B-0159, B-0160, B-0177, B-0178

Un verdict appartient à sa base autant qu'à sa cadence (`AGENTS.md`,
« Ce qui compte comme preuve ») : PVS, un néant en septembre, rendait
+11,67 en octobre ; le cache des recalculs, rejeté le 20 oct., rend
−2,28 % de temps le 2 déc. (J-2026-12-02-O). L'attic garde les rustines
écartées avec leur verdict ; ce jalon rejuge celles que le moteur a
dépassées (D-0055).

Depuis D-0076, il porte aussi B-0098, le relevé des techniques connues
jamais essayées : les sept qu'il retient, B-0108 à B-0114, y entrent à
leur rang (J-2026-12-14-J) — le même rattrapage, sur ce que le moteur
n'a jamais mesuré plutôt que sur ce qu'il a mesuré trop tôt.

**Son ordre, par la marge sur le coût** (D-0080, Théo, 15 déc.) :
d'abord ce qui ne demande pas de match (B-0120, le préchargement, à
arbre identique ; B-0121, un correctif de règle) ; B-0097 classé tout
de suite, ses rustines les mieux placées passant aux mêmes écrans que
les techniques neuves ; puis les plus grosses marges (B-0108, B-0122,
B-0116 et B-0111 qu'il attend, B-0109, B-0110, B-0112) ; la demande de
B-0124 sur le test de `engine/src/tt.rs` posée tôt, sans attendre son
rang ; en queue ce qui rend 0 à +5 au plus (B-0113, B-0125, B-0126,
B-0127, B-0114, le plus cher). **Les écrans se mènent en commun** : une
technique à +3 Elo coûte ~20 000 parties (F-0014), sept jobs de cinq
heures à `8+0,08`. **Il avance de front avec JA-0004**, chaque fois que
celui-ci attend la carte de Théo ou une génération.
B-0054, l'évaluation statique rangée dans la table, y entre après
B-0108 au tri de B-0065 (J-2026-12-21-AL) : à arbre identique, sans
match, elle touche la même table.

**La règle d'allocation** (D-0093, la deuxième suggestion de la revue
de cap, J-2026-12-21-T) : « de front » n'avait rendu qu'un lot de ce
jalon sur dix-sept depuis D-0080. **Chaque lot lancé pendant qu'un lot
de JA-0004 attend — une séance de la carte, une génération, un match —
est de ce jalon**, et le premier fut B-0121, puis l'écran de B-0108,
pendant le match de n10r16h512e (L-0053).

**Sa liste est gelée** depuis le 25 déc. (D-0119) : passée de 18 à 30 besoins en onze jours, elle ne finissait pas. Ses besoins ouverts restent à
faire, aucun ne s'abandonne ; une idée neuve va dans JA-0013.

## Fait quand

- [ ] chaque rustine écartée de l'attic est classée par ce qui a changé depuis son verdict, et les mieux placées ont leur nouveau verdict
- [ ] les techniques que le relevé de B-0098 retient ont chacune leur écran, et celles qu'il désigne leur verdict
