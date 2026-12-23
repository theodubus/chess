<!-- socle: couche=backlog zone=publique -->
# T-0123 — Écrire et mesurer le remplacement d'une même position dans la table, à la règle d'Obsidian, son arbre regardé avant le match

> statut : fait · origine : J-2026-12-23-Y · besoin : B-0124 · lu : backlog@eeb1c8a0 · ref : J-2026-12-23-AX

Le premier changement de B-0124 : `TranspositionTable::store_eval`
(`engine/src/tt.rs`) ne récrit rien quand l'entrée de même clé et de même
génération est plus profonde ; récrire si `prof + 4 + 2·PV ≥ prof stockée`.
Le terme de variante principale passe par un argument, et les écritures de
quiescence ne changent pas de règle (B-0108). D-0088 autorise la valeur de
nœuds du seul test `larbre_de_recherche_ne_bouge_pas_en_silence`.

**Avant le match**, l'arbre au rejeu, profondeur 12 : à l'écran de B-0108,
laisser la quiescence récrire une entrée profonde le portait à × 1,052. La
règle qui ferme sans match s'écrit avant le rejeu.

## Fait quand

- [x] l'arbre au rejeu, au journal, contre la règle écrite avant (J-2026-12-23-AE)
- [x] son verdict à `8+0,08`, l'attendu et le critère écrits avant, ou sa fermeture à l'écran (J-2026-12-23-AX)
