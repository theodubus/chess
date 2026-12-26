<!-- socle: couche=backlog zone=publique -->
# L-0076 — Lot JA-0009 : les cinq premières formes du quatrième écran, écrites, vérifiées et mesurées à 8+0,08

> statut : fait · origine : J-2026-12-24-M · après : T-0142, T-0143, T-0144, T-0145, T-0146 · lu : backlog@83f7384d · utilisation-début : 26 % @ 2026-12-24T14:10:00Z, 55 % @ 2026-12-27T20:00:00Z · ref : J-2026-12-26-N · utilisation-fin : inconnue

Les cinq formes que le quatrième écran désigne d'abord, dans l'ordre de ce que leur test a
démontré chez leur moteur (J-2026-12-24-M). Chacune est extraite de
`tools/attic/t0139-sonde-quatrieme-ecran.patch`, vérifiée en entier, commitée puis révoquée
aussitôt, son match écrit en deux temps avant son premier job (ADR-0054). Toutes touchent
`engine/src/search.rs`. Elles prennent la fin de la file, derrière T-0135. Deux gagnants se
composent et se remesurent ensemble avant d'entrer.

## Revues

### Passe 1 — 2026-12-24

Commits : aecf054f..ef63d9aa
- Bloquant : T-0144 rend moins que la nulle tenue quand la fenêtre l'enjambe
- Bloquant : le test de coupure de T-0144 reste vert sans la technique
- Bloquant : le test « en échec » de T-0143 porte sur une position sans échec
- Ouvre : rien
