<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**n10r16h512e s'embarque** (F-0007) : +11,50 ± 2,23 Elo contre
N10r16h512 à `8+0,08`, 22 400 parties (J-2026-12-21-AE) ; la révocation
révoquée en `11b85b4`, sur `claude/dreamy-archimedes-2kgddy-2`, à
fusionner par [#423](https://github.com/theodubus/chess/pull/423) à CI
verte. L-0053 close. La suite au backlog : B-0144 (la troisième
campagne SPSA), B-0145 (la série de force), le balayage de mutation
après la fusion (prédiction : chaque fichier à son plafond).

**#423 remplace #422** (D-0094, J-2026-12-21-AF) ; fermer #422 revient
à Théo (T-0096).

**L-0054** (D-0093) : T-0092, le pat de la quiescence (`f9d3d65`,
révoqué), **en match**, quatre jobs, fin vers 22 h 10 à 23 h 05 ;
critère : J-2026-12-21-X. T-0095, le candidat de B-0108 : commité sur
`11b85b4` dans une copie jetable, en revue sans contexte, puis sa
révocation et son match de quatre jobs contre `11b85b4`.

## Prochaines étapes

1. `tools/verify.sh` complet sur `11b85b4`, puis le push sur #423.
2. T-0095 : la revue traitée, le candidat et sa révocation d'un seul
   push, le match lancé, son attendu et son critère rappelés au journal
   avant le premier job.
3. Vers 23 h, le verdict de T-0092 ; puis #423 fusionnée, le balayage
   de mutation ; T-0090 et T-0094.
