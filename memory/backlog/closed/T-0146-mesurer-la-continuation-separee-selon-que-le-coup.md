<!-- socle: couche=backlog zone=publique -->
# T-0146 — Mesurer la continuation séparée selon que le coup précédent capturait

> statut : fait · origine : J-2026-12-24-M · besoin : B-0110 · lu : backlog@83f7384d · ref : J-2026-12-26-N

Forme `ccap` du quatrième écran, × 0,995 (J-2026-12-24-E) : la continuation tient deux tables, selon
que le coup précédent capturait ou non. Tests lus : J-2026-12-24-M, rang 5. La table double de taille :
**son temps par nœud se mesure avant son attendu en Elo.**

**Si elle entre** : l'assertion « leur fin » d'`engine/src/memory.rs` vise la fin des deux premières
grandes pages, devenue le milieu du bloc, à écrire sur sa taille ; et les commentaires « 4,7 Mio par
auxiliaire » d'`engine/src/search.rs` deviennent faux, le bloc passant de 4 à 8 Mio (J-2026-12-24-Q).

## Fait quand

- [x] le candidat, à l'arbre de sa variante au nœud près, avec son test, commité puis révoqué, sa rustine à l'attic
- [x] son verdict à `8+0,08`, l'attendu et le critère écrits avant, au journal : −3,74 ± 2,56 (J-2026-12-26-N)
