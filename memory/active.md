<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**Reprise** de la passation J-2026-12-03-H, le 3 déc. à 16 h 43, sur
la branche `ccr-5f6205e9-xuhqxj` partie de `main` à `75b7379`.

**Le balayage d'après le `θ` relevé** (J-2026-12-03-I) : rouge, issue
#353, `search.rs` 49 contre 46, `eval.rs` 98 contre 102 ; la
prédiction de J-2026-12-03-F tient. Les trois survivants neufs
tombaient sur le test des singulières à la profondeur 9, passé à la 11
par D-0057. Deux tués — une assertion de test à la garde singulière,
`le_commutateur_coupe_toute_extension_negative` —, `pv_node` noté ;
plafonds 47 et 98, re-mesurés en local sur leurs lignes.

## Prochaines étapes

1. La pull request de cette branche, fusionnée à CI verte ; puis le
   balayage suivant contre la prédiction de J-2026-12-03-I
   (`search.rs` 47, `eval.rs` 98), qui ferme l'issue #353.
2. B-0095 à découper (la vitesse des adversaires de `classes.yml`),
   puis B-0096, la série du réseau suivant sur le banc vérifié
   (JA-0008).
3. À chaque clôture de lot, ne pas commiter le rangement de
   C-0008@f5cf7dd7 (J-2026-11-30-W).
