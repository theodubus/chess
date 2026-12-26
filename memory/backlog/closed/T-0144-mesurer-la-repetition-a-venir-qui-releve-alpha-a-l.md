<!-- socle: couche=backlog zone=publique -->
# T-0144 — Mesurer la répétition à venir qui relève alpha à la nulle

> statut : fait · origine : J-2026-12-24-M · besoin : B-0114 · lu : backlog@83f7384d · ref : J-2026-12-25-BS

Forme `cyc` du quatrième écran, × 0,970, elle coupe 0,8 % des nœuds (J-2026-12-24-E) : si un coup
réversible ramène une position du chemin et qu'`alpha` est sous la nulle, `alpha` monte à la nulle,
et le nœud coupe si elle atteint `bêta`. Le coup se cherche parmi les coups légaux, sans tables
coucou, les clés de `cozy-chess` étant privées ; la fenêtre s'arrête au dernier coup nul
(`null_marks`), comme `is_repetition`. Tests lus : J-2026-12-24-M, rang 3. **Son temps par nœud se
mesure avant son attendu en Elo.**

**La forme de l'écran a un défaut, corrigé avant le match** (J-2026-12-24-Q) : `alpha` relevé à la nulle,
la futilité sautait le coup qui répète et la table coupait sur un majorant au-dessous ; le nœud rendait
moins que la nulle tenue. Il ne rend plus jamais moins. L'arbre n'est donc plus celui de `cyc`.

## Fait quand

- [x] le candidat, à l'arbre de sa variante hors la correction de J-2026-12-24-Q, avec ses tests, commité puis révoqué, sa rustine à l'attic
- [x] son verdict à `8+0,08`, l'attendu et le critère écrits avant, au journal
