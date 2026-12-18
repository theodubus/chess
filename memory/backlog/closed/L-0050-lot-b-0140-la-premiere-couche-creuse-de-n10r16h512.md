<!-- socle: couche=backlog zone=publique -->
# L-0050 — Lot B-0140 : la première couche creuse de n10r16h512l en registres de 256 bits

> statut : fait · origine : J-2026-12-18-AD · après : T-0086 · lu : backlog@fdf9821a · utilisation-début : 4 % @ 2026-12-19T01:20:00Z, 39 % @ 2026-12-20T20:00:00Z · ref : ce commit · utilisation-fin : 32 % @ 2026-12-19T01:20:00Z, 43 % @ 2026-12-20T20:00:00Z

T-0086 seule, le premier levier de B-0140 : le produit de la première
couche creuse (`sparse_product`, `engine/src/nnue.rs`) en registres de
256 bits, écrit dans le module AVX2 de ADR-0039, confronté en test à
la version scalaire au bit près, et entré seulement s'il rend du temps
au rejeu, à arbre identique, sur le candidat de n10r16h512l
(`141d085`). Il touche `engine/src/nnue.rs`, ses tests, le journal et
le chantier actif ; la mesure se fait au rejeu (skill
`mesurer-l-inference`), jamais par `tools/timing.sh`. T-0087 reste
hors du lot : un autre ordre de sommation flottant est un autre arbre
pour un réseau à couches.

## Revues

### Passe 1 — 2026-12-18

Commits : 259adaab..7f996252
- Ouvre : rien
