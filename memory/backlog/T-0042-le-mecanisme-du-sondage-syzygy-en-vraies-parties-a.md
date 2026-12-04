<!-- socle: couche=backlog zone=publique -->
# T-0042 — Le mécanisme du sondage Syzygy en vraies parties, avant l'Elo

> statut : ouvert · origine : J-2026-12-04-J · après : T-0040, T-0041 · besoin : B-0058 · lu : backlog@c73946d7

« Mesurer le mécanisme avant d'en mesurer l'effet en Elo » : avant le
match, ce que les tables touchent en vraies parties, sur le commit de
T-0040. Ce qu'elle mesure et l'attendu s'écrivent avant de lancer
(skill `passer-a-l-ecran`).

## Fait quand

- [ ] écrits avant : ce que la mesure compte, ce qui la contiendrait, et l'attendu
- [ ] sur les parties d'un match à `8+0,08` : la part de parties qui atteignent cinq pièces ou moins après une prise ou un coup de pion, et la part de coups joués dans les tables
- [ ] en rejouant ces parties avec et sans tables : les sondages par recherche, `tbhits` par seconde, et le coût d'un sondage, conversion comprise
- [ ] au journal : ce que ces nombres bornent de l'effet, la taille du match de T-0043 qui en découle, et s'il faut une profondeur minimale de sondage ou un sondage en quiescence (un réglage de F-0010, mesuré avant d'être posé)
