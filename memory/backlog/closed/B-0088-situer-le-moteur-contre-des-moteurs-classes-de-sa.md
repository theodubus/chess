<!-- socle: couche=backlog zone=publique -->
# B-0088 — Situer le moteur contre des moteurs classés de sa force, sur un banc d'essai étalonné

> statut : fait · origine : J-2026-11-30-Q · lu : backlog@c3818913 · ref : ce commit

La première série contre des moteurs classés (J-2026-11-30-P) place le
moteur à ~3 414 ± 38 sur la liste 40/15 de la CCRL, au-dessus de
l'attendu, contre des adversaires de 3 153 à 3 313 qu'il bat à 70-79 %.
Deux faiblesses : à ce score, une partie informe mal ; et le banc de
`.github/workflows/classes.yml` n'a jamais été étalonné, de sorte qu'un
biais commun aux adversaires (cadence, livre, conditions) ne se voit
pas dans leur accord.

**La spécification** :
- **Des adversaires de sa force** : deux ou trois moteurs notés de
  ~3 350 à ~3 500 sur la liste 40/15 à 1 CPU, chacun avec un tag à la
  version notée, dont le SHA se vérifie, et une recette qui se construit
  sous Linux, comme les quatre d'aujourd'hui. La liste lue le 30 nov. :
  `memory/archives/ccrl-4015-open-source-1cpu-2026-11-27.txt`.
- **L'étalonnage du banc** : un mode de `.github/workflows/classes.yml`
  où deux adversaires notés jouent l'un contre l'autre, dans les mêmes
  conditions ; d'abord Mr Bob (3 312) contre Demolito (3 153), ~72 %
  attendus ; ~200 parties pour ± 50 sur l'écart.
- **Seize parties par job** à l'équivalent 40/15 : le plus long job de
  la première série a pris 4 h 08 pour quatorze ; l'entrée `parties` de
  `.github/workflows/classes.yml` le dit.
- L'attendu, la puissance et les heures de runner s'écrivent avant de
  lancer (skill `situer-le-moteur`).

## Satisfait quand

- [x] le banc retrouve, dans sa marge, l'écart de la CCRL entre deux adversaires notés, ou l'écart qu'il ne retrouve pas est nommé — Texel contre akimbo retrouvé (J-2026-12-01-U) ; Mr Bob contre Demolito non, −57 ± 33, nommé dans F-0011 (J-2026-12-02-A), sa cause à trancher dans B-0093
- [x] une série contre des adversaires notés de ~3 350 à ~3 500 est relevée, et F-0011 la porte — Willow, akimbo, Texel et Stockfish 19, rapportés séparément (J-2026-12-01-H, J-2026-12-01-R)
