<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**Le pat de la quiescence est entré** (B-0121) : −1,12 ± 2,93 Elo à
`8+0,08`, le critère tenu (J-2026-12-21-AK) ; `23e334b` et `ab3de2c`.
L-0054 et L-0056 closes ; D-0096 validée, trois besoins abandonnés.

**[#423](https://github.com/theodubus/chess/pull/423)** porte
n10r16h512e, le pat et le tri ; `tests.regression` du socle la refuse
à tort (J-2026-12-21-AN) ; la mise à jour du socle, prête, doit la
débloquer (J-2026-12-21-AP). #422 fermée par Théo.

**L-0055** : T-0095, le candidat de B-0108 (`e9f8f4b`), en match
contre `7e30af3`, sans le pat ; runs 50900382691 à 50900395568, fin
vers 3 h 10 à 3 h 20 ; critère : J-2026-12-21-AH. S'il gagne, il se
rebâtit sur `23e334b` et se remesure.

## Prochaines étapes

1. La mise à jour du socle (skill `socle-update`) ; #423 à CI verte,
   fusionnée ; le balayage de mutation contre l'attendu de
   J-2026-12-21-AM.
2. Le verdict de T-0095 ; la clôture de L-0055.
3. Les quotas doublés jusqu'au 4 janv. (C-0025) pour toute mesure de coût.
4. Le lot de T-0090 (B-0132), avec B-0080 et B-0081.
