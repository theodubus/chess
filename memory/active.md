<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**n10r16h512e s'embarque** (F-0007) : +11,50 ± 2,23 Elo contre
N10r16h512 à `8+0,08` (J-2026-12-21-AE) ; la révocation révoquée en
`11b85b4`, `tools/verify.sh` complet vert. L-0053 close. La suite au
backlog : B-0144 (la troisième campagne SPSA), B-0145 (la série de
force), le balayage de mutation après la fusion (prédiction : chaque
fichier à son plafond).

**[#423](https://github.com/theodubus/chess/pull/423)**, sur
`claude/dreamy-archimedes-2kgddy-2`, remplace #422 (D-0094,
J-2026-12-21-AF) : à fusionner par la méthode « merge » à CI verte ;
fermer #422 revient à Théo (T-0096).

**L-0054** : T-0092, le pat de la quiescence (`f9d3d65`, révoqué), en
match, runs 50842441767 à 50842454635, deux jobs finis à 22 h 13 ;
critère : J-2026-12-21-X.

**L-0055** : T-0095, le candidat de B-0108 (`e9f8f4b`, révoqué par
`c05e15c`), en match contre `7e30af3`, runs 50900382691 à 50900395568,
lancés à 22 h 13, fin vers 3 h 10 à 3 h 20 ; critère : J-2026-12-21-AH.

## Prochaines étapes

1. Le verdict de T-0092 (skill `rendre-un-verdict`) ; s'il passe, le
   correctif rentre par un nouveau commit au même code, le test du
   filtre dans un commit à part ; si T-0095 passe aussi, le second se
   remesure sur le premier (J-2026-12-21-AG). La clôture de L-0054.
2. #423 fusionnée à CI verte ; le balayage de mutation sur `main`.
3. Pendant le match de T-0095 : T-0094 (B-0065), T-0090 (B-0132).
4. Vers 3 h 20, le verdict de T-0095, la clôture de L-0055.
