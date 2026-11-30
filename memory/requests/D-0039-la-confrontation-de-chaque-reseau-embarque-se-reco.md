<!-- socle: couche=demandes zone=publique -->
# D-0039 — La confrontation de chaque réseau embarqué se recopie dans le test du réseau embarqué sans redemander, et les réseaux de test de nnue-validation suivent la largeur

> date : 2026-11-30 · forme : séance

## Question posée

Valider la recopie de la confrontation de N10r10h512 dans les tests, et en faire la règle pour chaque réseau embarqué ?

Les tests que le changement touche :
1. `le_reseau_embarque_evalue_comme_son_entraineur` (`engine/src/nnue.rs`) : sa table `CONFRONTATION` de 18 positions × (moteur, bullet) passe des valeurs de N9w50s800 à celles de N10r10h512 — par exemple, la position initiale : (62, 75) → (70, 63). Les 18 lignes sont recopiées telles quelles de `reseaux/n10r10h512-768x10hm-512-s8-800.sortie.txt` (écart médian 7, maximal 15 ; admis 15 et 50). La tolérance du test ne change pas.
2. `un_fichier_tronque_est_une_erreur` et `l_ecart_apparie_d_un_reseau_a_lui_meme_est_nul` (`tools/src/bin/nnue_validation.rs`) : leurs réseaux d'entrée passent de N5l et N5r4 (256 unités) à N10h512 et N10r10h512 (512 unités), parce que l'outil ne charge que la largeur du binaire. Leurs assertions ne changent pas.
3. `un_reseau_d_une_autre_architecture_est_refuse` : ses assertions restent telles quelles, six s'ajoutent.

Les réponses :
- `valider` : ce réseau-ci seulement. Au prochain réseau embarqué, la table changera encore et la question reviendra.
- `valider-et-regle` : celui-ci, plus une règle permanente. À chaque futur réseau embarqué, l'agent recopie la confrontation que `tools/nnue-train` imprime dans ce test, et fait suivre la largeur aux réseaux de test de `nnue-validation`, sans redemander. Tout autre changement de ces tests revient à Théo : la tolérance, le nombre de positions, une suppression.
- `refuser` : N9w50s800 reste le réseau qui joue, et les +49 Elo n'entrent pas.
