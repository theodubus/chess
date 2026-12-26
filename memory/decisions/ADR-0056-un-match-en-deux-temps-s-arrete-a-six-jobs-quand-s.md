<!-- socle: couche=decisions zone=publique -->
# ADR-0056 — Un match en deux temps s'arrête à six jobs quand son point est à zéro ou dessous

> statut : acceptée · date : 2026-12-26 · ref : D-0124@21d1feb3, ADR-0054@886030d5, F-0022@fa7e964e, J-2026-12-26-AE@41c7c71a · lu : decisions@18eb227b

## Contexte

Sous ADR-0054, un match à petit attendu joue douze jobs avant tout regard, même quand il part mal. La file est passée de 17 à 38 matchs en un jour : c'est la place qui manque, plus le candidat.

## Décision

Un match en deux temps qui porte `abandon = true` lance six jobs. Tous finis, un point à zéro ou dessous l'abandonne ; au-dessus, il va à ses douze jobs et ADR-0054 reprend, inchangée. **Jamais
d'adoption à six** : ce serait un regard de plus sur le même gain. Ses six jobs se lisent par `tools/mettre-en-commun.sh --abandon`. Un match déjà parti sous l'ancienne règle la garde.

## Conséquences

À la simulation : 14,9 → 12,3 jobs par match, faux gains 2,4 → 2,3 %, un vrai +2,5 adopté 70 → 68 %, l'Elo acquis pour 100 jobs 9,2 → 11,0 (J-2026-12-26-AE). Sur les vingt-deux matchs d'avant,
sept arrêtés plus tôt, aucun adopté perdu ; ce compte-là a servi à choisir la règle et ne la prouve pas. Un verdict rendu à six jobs dit moins bien l'ampleur d'une perte : ± 3,6 au lieu de ± 2,6.
Pour défaire : retirer la clé de la file.
