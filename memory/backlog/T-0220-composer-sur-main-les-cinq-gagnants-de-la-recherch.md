<!-- socle: couche=backlog zone=publique -->
# T-0220 — Composer sur main les cinq gagnants de la recherche, l'échelle matérielle, le remplacement en table, la continuation amortie, la fuite et la profondeur abaissée, mesurer leur groupe, puis le faire entrer

> statut : ouvert · origine : J-2027-01-01-B · besoin : B-0160 · lu : backlog@d0f03a21

Cinq formes, chacune en `reglage!` éteint, dans un seul commit de mesure sur `main`, révoqué aussitôt ; puis un match du groupe, les réglages au seul candidat (skill `passer-a-l-ecran`, point 5) :
- **l'échelle matérielle**, +6,78 ± 2,53, le **remplacement en table et son coup**, +5,69 ± 2,53, la **continuation amortie sur sa somme**, +3,74 ± 2,52 (J-2027-01-01-B) ;
- **la fuite**, +3,02 ± 1,80 sur une base plus ancienne (J-2026-12-31-K) : le papillon par cases attaquées, entré depuis, peut en avoir pris une part ;
- **la profondeur abaissée**, +1,96 ± 1,78, pas adoptée à deux centièmes près (J-2026-12-31-S), rejouée ici parce que la base a changé.

La continuation amortie et la profondeur abaissée déplacent chacune la note de la LMR (`LMR_NOTE_OFFSET`, 2 375 et 2 800 seules) : ensemble, le décalage se recale à réduction moyenne tenue.

Chaque forme que son contrôle à `60+0,6` arrêterait quitte le groupe (J-2027-01-01-B).

**À l'entrée**, relevé par la revue (J-2027-01-01-D) :
- remettre 4 et 6 plis en clair dans `un_resultat_un_peu_moins_profond_recrit_la_meme_position` ;
- un test qui garde le branchement de l'abaissement (`la_profondeur_abaissee_apres_un_relevement_change_l_arbre`, de `77e301f6`), de l'échelle et de la fuite ;
- une demande à Théo pour les neuf tests qui tombent sous le groupe, et le nombre de nœuds du banc (D-0095).

## Fait quand

- [x] chaque forme seule rend son commit mesuré au nœud près, sur leur base, et toutes éteintes `main` au nœud près (J-2027-01-01-D)
- [x] l'arbre du groupe et du groupe privé de chaque membre à la profondeur 16, contre un attendu écrit avant, au journal (J-2027-01-01-D)
- [x] le match du groupe dans la file, son attendu, son critère et sa puissance écrits avant (`907864f5`, J-2027-01-01-D)
- [x] son verdict à `8+0,08`, +12,29 ± 2,49, puis celui de son contrôle à `60+0,6`, +11,98 ± 5,16, au journal (J-2027-01-02-C)
- [ ] le match de retrait de la fuite, que son critère demande sous +13, au journal
- [ ] le groupe entré dans `main`, ou la raison écrite de ne pas l'entrer
