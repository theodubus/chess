<!-- socle: couche=backlog zone=publique -->
# L-0091 — Lot JA-0009 : le groupe des gagnants composé et mis en match, et la campagne SPSA élargie qui le suit

> statut : fait · origine : J-2026-12-26-T · après : T-0177, T-0179 · lu : backlog@369b265f · utilisation-début : 10 % @ 2026-12-26T13:10:00Z, 83 % @ 2026-12-28T02:00:00Z · ref : J-2026-12-28-A · utilisation-fin : 7 % @ 2026-12-28T14:00:00Z, 78 % @ 2026-12-28T14:00:00Z

Les deux touchent `engine/src/search.rs`, et la campagne part de ce que le groupe laisse : ProbCut et les tranquilles sans tri d'abord, puis leurs marges et trente-quatre autres
grandeurs réglées ensemble. S'y joint `places`, la part de la file laissée à une campagne.

## Revues

### Passe 1 — 2026-12-26

Commits : 646b8df1..96cf4e49
- Bloquant : un camp de la campagne descendait l'élagage par compte sous son plancher et sautait des captures perdantes ; `lmp_threshold` borné à trois
- Ouvre : rien

### Passe 2 — 2026-12-28

Commits : 7bd4cbd7..18776b21
- Ouvre : rien. Aucun bloquant ; sept constats écartés, dont deux corrigés au passage, les commentaires aux anciennes valeurs et le plancher de `SINGULAR_MARGIN` (J-2026-12-28-A).
