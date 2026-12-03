<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**Reprise** de la passation J-2026-12-03-H, le 3 déc. à 16 h 43, sur
la branche `ccr-5f6205e9-xuhqxj` partie de `main` à `75b7379`.

**Le balayage d'après le `θ` relevé** (J-2026-12-03-I), rouge, issue
#353 ; **revu** (J-2026-12-03-L) : trois bloquants corrigés, dont
`pv_node`, noté à tort, que le banc voit à la profondeur 7. Le test
`larbre_de_la_profondeur_7_est_celui_qu_annonce_la_doc` met la 7 hors
`#[ignore]` ; recriblés en local, les survivants notés tombent à 45
(`search.rs`) et 70 (`eval.rs`) : ce sont les plafonds.

**D-0058** (J-2026-12-03-K) : B-0100 en réserve jusqu'à la prochaine
campagne SPSA ; JA-0003 a ses deux cases cochées, sa clôture attend le
tri de la réserve.

**L'ordre des jalons** : D-0059, en attente de Théo ; recommandé, JA-0003 → JA-0008 réduit
au banc → JA-0004 (B-0096 y passant) → JA-0009 en parallèle → JA-0005 ;
**pas décidé**, rien n'est changé avant sa réponse.

## Prochaines étapes

1. La pull request de cette branche, fusionnée à CI verte ; puis le
   balayage suivant contre la prédiction de J-2026-12-03-L
   (`search.rs` 45, `eval.rs` 70), qui ferme l'issue #353.
2. Le lot de T-0034 (B-0095, JA-0008) ; à sa clôture, le tri de la
   réserve puis `socle close JA-0003` (D-0058).
3. L'ordre des jalons, s'il est validé : B-0096 dans JA-0004, les
   `après` de JA-0004 et de JA-0005.
4. À chaque clôture de lot, ne pas commiter le rangement de
   C-0008@f5cf7dd7 (J-2026-11-30-W).
