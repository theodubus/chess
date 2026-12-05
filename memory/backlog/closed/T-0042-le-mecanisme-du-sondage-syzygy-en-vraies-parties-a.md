<!-- socle: couche=backlog zone=publique -->
# T-0042 — Le mécanisme du sondage Syzygy en vraies parties, avant l'Elo

> statut : fait · origine : J-2026-12-04-J · après : T-0040, T-0041 · besoin : B-0058 · lu : backlog@c73946d7 · ref : ce commit

« Mesurer le mécanisme avant d'en mesurer l'effet en Elo » : avant le
match, ce que les tables touchent en vraies parties, sur le commit de
T-0040. Ce qu'elle mesure et l'attendu s'écrivent avant de lancer
(skill `passer-a-l-ecran`).

## Fait quand

- [x] écrits avant : ce que la mesure compte, ce qui la contiendrait, et l'attendu — J-2026-12-05-A
- [x] sur les parties d'un match à `8+0,08` : la part de parties qui atteignent cinq pièces ou moins après une prise ou un coup de pion, et la part de coups joués dans les tables — 15,0 % et 6,9 % (J-2026-12-05-B)
- [x] en rejouant ces parties avec et sans tables : les sondages par recherche, `tbhits` par seconde, et le coût d'un sondage, conversion comprise — en partie, où J-2026-12-05-A les plaçait : médiane 264, 9 781 par seconde, 3,18 µs (J-2026-12-05-B) ; au rejeu, à 10 puis 12 : médiane 12 et 14, 12 262 et 9 826 par seconde, 9,63 et 6,20 µs (J-2026-12-05-F)
- [x] au journal : ce que ces nombres bornent de l'effet, la taille du match de T-0043 qui en découle, et s'il faut une profondeur minimale de sondage ou un sondage en quiescence (un réglage de F-0010, mesuré avant d'être posé) — quatre jobs, ni l'une ni l'autre, F-0010 (J-2026-12-05-B)
