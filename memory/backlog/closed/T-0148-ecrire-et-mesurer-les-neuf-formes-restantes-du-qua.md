<!-- socle: couche=backlog zone=publique -->
# T-0148 — Écrire et mesurer les neuf formes restantes du quatrième écran, une fois lus les verdicts des cinq premières

> statut : fait · origine : J-2026-12-24-M · besoin : B-0115 · après : T-0142, T-0143, T-0144, T-0145, T-0146, T-0154 · lu : backlog@97aef036 · ref : J-2026-12-29-R

Quatorze formes du quatrième écran (T-0139) restaient candidates après la relecture de leurs tests ; cinq
sont parties (T-0142 à T-0146). Les neuf autres, dans l'ordre de ce que leur test a démontré chez leur
moteur (J-2026-12-24-M), leur arbre à la profondeur 16 entre parenthèses (J-2026-12-24-E) :

1. `petit:428`, la petite ProbCut par la table (× 0,895), presque toute hors échec, là où Stockfish n'a
   rien mesuré ; `cc4`, la correction à quatre plis (× 0,968) ; `basly` (× 0,981) ; `r96` (× 0,997) ;
   `nul1` (× 0,992, B-0114) ;
2. sans test trouvé dans les quatre dépôts lus : `etc:4` (× 0,901, son temps par nœud à mesurer
   d'abord), `qsoft` (× 0,968), `nul2` (× 0,982), `fin` (× 1,011).

Leur code est dans `tools/attic/t0139-sonde-quatrieme-ecran.patch`. **Les verdicts des cinq premières
décident du nombre** : si l'écart entre l'arbre et l'Elo s'y confirme (T-0136), seules celles dont un
test démontre un gain ailleurs partent en match ; les autres se ferment, la raison au journal.

**S'y ajoutent**, de T-0154 (J-2026-12-25-AD) : le multi-cut (× 0,983), `pap` (× 1,013), puis `echec` et `fuite` en dernier.

**Les quatre sans test sont tranchées** (J-2026-12-25-AZ) : `qsoft` part en match par T-0152 ; `nul2` et `fin` se ferment ; `etc` coûte plus de temps
qu'elle n'épargne de nœuds, à rouvrir si son sondage lit la clé de l'enfant par différence, comme T-0144.

**Les verdicts** : l'historique des premiers plis, −0,74 ± 3,65, abandonné à six jobs (J-2026-12-28-C) ; la petite ProbCut, +1,17 ± 1,81, pas adoptée au second regard (J-2026-12-28-Q) ; la correction à quatre plis, +0,37 ± 1,81, pas adoptée au second regard (J-2026-12-28-Z) ; la nulle oscillante, +1,12 ± 1,80, pas adoptée au second regard (J-2026-12-29-C) ; l'enfant qui réfute, de T-0171, −4,38 ± 3,66, abandonné à six jobs (J-2026-12-29-D) ; la table au bord des cinquante coups, +0,41 ± 2,53, abandonnée au premier regard (J-2026-12-29-R). Aucune n'entre. Les verdicts du multi-cut, de `pap`, d'`echec` et de `fuite`, que T-0171 a mis dans la file, passent à T-0206.

## Fait quand

- [x] les formes qui partent, choisies sur les cinq premiers verdicts et sur T-0136, au journal, avec la raison de celles qui se ferment
- [x] de chacune des neuf qui part (les quatre venues de T-0154 : T-0206) : son candidat à l'arbre de sa variante, à l'attic, et son verdict à `8+0,08`, l'attendu et le critère écrits avant
