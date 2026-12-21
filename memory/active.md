<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**Le pat de la quiescence entre** (B-0121) : −1,12 ± 2,93 Elo à
`8+0,08` sur 11 200 parties contre son parent, le critère d'un
correctif de règle tenu sur chaque match et sur l'ensemble
(J-2026-12-21-AK) ; rentré par `23e334b` (« fix: ») et `ab3de2c` (le
test du filtre), le banc à 87 283 nœuds. L-0054 close.

**[#423](https://github.com/theodubus/chess/pull/423)**, sur
`claude/dreamy-archimedes-2kgddy-2`, remplace #422 (D-0094,
J-2026-12-21-AF) et porte maintenant n10r16h512e et le pat : à
fusionner par la méthode « merge » à CI verte ; fermer #422 revient à
Théo (T-0096). Après la fusion, le balayage de mutation sur `main`, sa
prédiction écrite avant.

**L-0055** : T-0095, le candidat de B-0108 (`e9f8f4b`, révoqué par
`c05e15c`), en match contre `7e30af3`, sans le correctif du pat ; runs
50900382691 à 50900395568, lancés à 22 h 13, fin vers 3 h 10 à
3 h 20 ; critère : J-2026-12-21-AH. S'il gagne, il se rebâtit sur
`23e334b` et se remesure avant d'entrer (J-2026-12-21-AG, point 5).

**L-0056 close** : le tri de B-0065 (J-2026-12-21-AL) ;
D-0096 attend Théo.

## Prochaines étapes

1. #423 à CI verte, fusionnée ; le balayage de mutation sur `main`.
2. D-0096 : consigner la réponse de Théo quand elle vient.
3. Vers 3 h 20, le verdict de T-0095, la clôture de L-0055.
4. Ensuite : T-0090 (B-0132), dans un lot à part.
