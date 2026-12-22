<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**Le pat de la quiescence est entré** (B-0121) : −1,12 ± 2,93 Elo à
`8+0,08`, le critère tenu (J-2026-12-21-AK) ; `23e334b` et `ab3de2c`.
L-0054 et L-0056 closes ; D-0096 validée, trois besoins abandonnés.

**[#423](https://github.com/theodubus/chess/pull/423)** porte
n10r16h512e, le pat et le tri, et la mise à jour du socle aux notes
2026-12-21-n, dont la note n corrige le faux refus de
`tests.regression` (J-2026-12-21-AQ) : la CI de `c6df1f5` le rend
vert, seul `protege.fichiers` rouge, qui attend D-0098, l'approbation
de ses 21 fichiers protégés par Théo ; D-0097 est sans objet
(J-2026-12-22-A).

**L-0055** : T-0095, le candidat de B-0108 (`e9f8f4b`), en match
contre `7e30af3`, sans le pat ; runs 50900382691 à 50900395568, fin
vers 3 h 10 à 3 h 20 ; critère : J-2026-12-21-AH. S'il gagne, il se
rebâtit sur `23e334b` et se remesure.

## Prochaines étapes

1. La réponse de Théo à D-0098 ; #423 à CI verte, fusionnée par un
   commit de fusion ; le balayage de mutation contre l'attendu de
   J-2026-12-21-AM.
2. Le verdict de T-0095 ; la clôture de L-0055.
3. La mémoire canonique à 12 octets de son budget (note 2026-12-21-g) :
   avant le prochain fait, en archiver au journal un qui ne sert plus.
4. Les quotas doublés jusqu'au 4 janv. (C-0025) pour toute mesure de coût.
5. Le lot de T-0090 (B-0132), avec B-0080 et B-0081.
