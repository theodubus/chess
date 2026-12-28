<!-- socle: couche=backlog zone=publique -->
# B-0153 — Écranter à la profondeur que le moteur joue : 17 plis de médiane à 8+0,08, quand l'écran se lit à 12

> statut : fait · origine : J-2026-12-23-BA · lu : backlog@80c8504c · ref : J-2026-12-28-L

Le skill `passer-a-l-ecran` juge une forme sur son arbre à la profondeur 12, et F-0016 donne 12,5
plis de médiane à `8+0,08`, sur un binaire de septembre. Le moteur d'aujourd'hui y joue à **17**
(quartiles 15,5 et 19, J-2026-12-23-BA). Une forme bornée en profondeur s'éteint quand on cherche plus
loin : `amoins:2` passe de × 0,624 à la 10 à × 0,950 à la 14. Quatre coupes jugées bonnes à la 12
n'ont rendu aucun Elo.

**Ce que ça touche** : les formes que l'écran a désignées, celles qu'il a fermées — B-0029 garde
ProbCut, le multi-cut et le razoring pour 60+0,6, « où le moteur cherche à seize plis et plus », ce
qu'il fait maintenant à `8+0,08` —, et les décalages calés pour tenir la réduction moyenne. **Coût** :
des minutes de conteneur, aucun match ; une position coûte 2,3 fois plus à la 14 qu'à la 12, et
autant de la 14 à la 16.

## Satisfait quand

- [x] ce que la profondeur 12 et la 16 disent des formes dont l'Elo est mesuré, au journal (J-2026-12-28-L)
- [x] la profondeur où un écran se lit, décidée sur cette mesure et écrite dans le skill `passer-a-l-ecran` : la 16
- [x] F-0016 porte la profondeur jouée par le moteur d'aujourd'hui
