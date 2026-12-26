<!-- socle: couche=backlog zone=publique -->
# L-0087 — Lot JA-0013 : l'étage des tranquilles sans tri, écrit, mesuré et mis en match ; l'horizon sans incrément entré

> statut : fait · origine : J-2026-12-25-BN · après : T-0175 · lu : backlog@4fe1e59b · utilisation-début : 29 % @ 2026-12-25T20:50:00Z, 70 % @ 2026-12-28T02:00:00Z · ref : J-2026-12-26-AC · utilisation-fin : inconnue

T-0175, l'étage des tranquilles sans tri, écrit sur le `main` qui porte T-0173, mesuré au rejeu, puis mis dans la file ; il touche `engine/src/search.rs` seul.
S'y joint l'entrée de l'horizon sans incrément, dont les verdicts sont tombés avant le lot (T-0162, close), et son match suivant dans la file (T-0176).

## Revues

### Passe 1 — 2026-12-25

Commits : c1a29d7a..462a68a2 + arbre de travail 976bf84051cd
- Bloquant : le candidat fait tomber un test dont l'affirmation est fausse sur `main` ; D-0121, son match l'attend
- Bloquant : la taille attendue de l'ardoise changée sans demande ; D-0121 aussi
- Ouvre : rien
