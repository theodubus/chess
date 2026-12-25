<!-- socle: couche=backlog zone=publique -->
# B-0162 — Rendre du temps par l'ordre des coups et les historiques, à arbre identique

> statut : ouvert · origine : D-0119 · lu : backlog@90415625

J-2026-12-25-G l'a compté à l'échantillonnage : l'ordre des coups prend 14 % du temps du moteur, dont 8 pour noter les tranquilles, et les
historiques et la correction 5 % de plus. C'est le premier poste hors du réseau, et rien ne l'a encore visé. Un gain de temps à arbre identique
entre sans match (ADR-0036) : × 0,99 vaut ~1,5 Elo (F-0015).

**Une piste essayée** par le relecteur de la cinquième revue de cap : le papillon et la continuation en `i16` au lieu d'`i32`
(`tools/attic/cap5-historiques-i16.patch`), × 0,990 du temps, de 0,964 à 1,014, machine chargée, non démontré.

**La limite connue** : un cache de structure de pions ne paie pas sur ce moteur (« Pièges de mesure ») ; ce qui se gagne ici est de la mémoire lue, pas
un calcul épargné.

## Satisfait quand

- [x] ce que coûte chaque part de l'ordre des coups, mesuré par doublement ou par retrait, au journal (J-2026-12-25-BI)
- [x] ce qui rend du temps à arbre identique, démontré par `rejeu.yml` sur les runners, est dans `main` ; ou la raison qu'il n'y ait rien (J-2026-12-25-BJ)
- [ ] le tri de l'étage des tranquilles, premier poste, remplacé ou gardé sur la mesure d'un match, l'arbre changeant (T-0175)
