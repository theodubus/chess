<!-- socle: couche=backlog zone=publique -->
# T-0144 — Mesurer la répétition à venir qui relève alpha à la nulle

> statut : ouvert · origine : J-2026-12-24-M · besoin : B-0114 · lu : backlog@83f7384d

Forme `cyc` du quatrième écran, × 0,970, elle coupe 0,8 % des nœuds (J-2026-12-24-E) : si un coup
réversible ramène une position du chemin et qu'`alpha` est sous la nulle, `alpha` monte à la nulle,
et le nœud coupe si elle atteint `bêta`. Le coup se cherche parmi les coups légaux, sans tables
coucou, les clés de `cozy-chess` étant privées ; la fenêtre s'arrête au dernier coup nul
(`null_marks`), comme `is_repetition`. Tests lus : J-2026-12-24-M, rang 3. **Son temps par nœud se
mesure avant son attendu en Elo.**

## Fait quand

- [ ] le candidat, à l'arbre de sa variante au nœud près, avec son test, commité puis révoqué, sa rustine à l'attic
- [ ] son verdict à `8+0,08`, l'attendu et le critère écrits avant, au journal
