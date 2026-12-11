<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**L-0031, verdict rendu, crible en vol** (J-2026-12-11-L) : à
`8+0,08`, N10r16h512 au facteur 2,85 (A, `a61efa5`) passe,
+2,81 ± 2,20 ; à 3,62 (B), non. A est embarqué, à 2,85, après son
crible de mutation : run 48885820145, lancé le 11 déc. à 23 h 06,
prédiction 128, fin vers 2 h 30 à 3 h. T-0054 attend l'embarquement :
son arbre est prêt sur la branche, `9456eaa` révoquée, sans pull
request avant le crible ; `tools/verify.sh` en cours dessus.

**B-0023, générée** (J-2026-12-11-D), expiration du 8 au 11 mars 2027
(F-0005). T-0049, les deux réseaux sur la carte de Théo, attend son
retour ; T-0050, leur verdict.

## Prochaines étapes

1. Le crible contre sa prédiction ; l'embarquement (skill
   `embarquer-un-reseau`) : `9456eaa` révoquée sur `main`,
   `tools/verify.sh` en entier, la pull request en `merge` ; F-0007,
   F-0008, F-0009 ; le balayage après la fusion ; B-0020, L-0031 clos.
2. Au backlog : B-0096, B-0024, la campagne SPSA de B-0017, B-0100.
3. T-0049 au retour de Théo, puis T-0050.
4. JA-0004 : B-0021, B-0022, B-0024, B-0096 à découper. JA-0009 :
   B-0097, prêt à découper. B-0101 au prochain lot de rangement.
