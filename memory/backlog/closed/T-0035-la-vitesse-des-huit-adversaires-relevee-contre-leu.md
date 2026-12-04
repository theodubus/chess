<!-- socle: couche=backlog zone=publique -->
# T-0035 — La vitesse des huit adversaires relevée contre leurs binaires officiels, et chaque adversaire trop lent reconstruit ou remplacé par son binaire

> statut : fait · origine : J-2026-12-03-J · après : T-0034 · besoin : B-0095 · lu : backlog@3122acc7 · ref : J-2026-12-04-C

Les runs `vitesse` des huit adversaires de `classes.yml`, leur relevé
au journal et dans `tools/README.md` ; puis, pour chaque adversaire plus
lent que son binaire officiel au-delà de la dispersion du témoin, un
commit qui le construit autrement (les options du binaire officiel,
quand l'auteur les dit) ou lui fait jouer son binaire officiel, épinglé
par son empreinte, avant la série de B-0096.

## Fait quand

- [x] chaque adversaire a son run `vitesse`, et son écart à son binaire officiel, ou l'absence de binaire, est écrit au journal et dans `tools/README.md`
- [x] chaque adversaire plus lent que son binaire au-delà de la dispersion est reconstruit ou joue son binaire officiel épinglé, et un run `vitesse` le montre à sa vitesse ; ou aucun ne l'est, et le relevé le dit
