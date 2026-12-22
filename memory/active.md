<!-- socle: couche=actif zone=publique -->
# Chantier actif

Réécrit au fil du travail et borné. Ce qui en sort s'archive dans le journal.

## En cours

**T-0095 a gagné** : la table dans la quiescence rend +7,38 ± 2,92 Elo
à `8+0,08` sur 11 200 parties, contre sa base sans le pat, la borne
basse +4,46 (J-2026-12-22-B) ; L-0055 close. Le pat entré seul
d'abord, elle se remesure sur lui avant d'entrer.

**L-0057** : T-0097, le candidat rebâti sur la tête de la branche,
qui porte le pat (`tools/attic/b0108-table-quiescence-sur-pat.patch`) ;
même arbre que `e9f8f4b` au banc et aux six positions au réseau.
Commité, révoqué, puis son match de quatre jobs à `8+0,08`, le
critère écrit avant.

**[#423](https://github.com/theodubus/chess/pull/423)** porte
n10r16h512e, le pat et le tri, la mise à jour du socle aux notes
2026-12-21-n, et désormais L-0057 : seul `protege.fichiers` y est
rouge, qui attend D-0098, l'approbation de ses 21 fichiers protégés
par Théo ; D-0097 est sans objet (J-2026-12-22-A).

## Prochaines étapes

1. Le match de T-0097 et son verdict ; s'il passe, la révocation
   révoquée, puis #423.
2. La réponse de Théo à D-0098 ; #423 à CI verte, fusionnée par un
   commit de fusion ; le balayage de mutation contre l'attendu de
   J-2026-12-21-AM, et celui du candidat s'il entre.
3. La mémoire canonique à 12 octets de son budget (note 2026-12-21-g) :
   avant le prochain fait, en archiver au journal un qui ne sert plus.
4. Les quotas doublés jusqu'au 4 janv. (C-0025) pour toute mesure de coût.
5. Pendant le match : le lot de T-0090 (B-0132), avec B-0080 et B-0081.
