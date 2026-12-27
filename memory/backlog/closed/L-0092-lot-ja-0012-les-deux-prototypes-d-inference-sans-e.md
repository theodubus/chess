<!-- socle: couche=backlog zone=publique -->
# L-0092 — Lot JA-0012 : les deux prototypes d'inférence sans entraînement, les couches à huit bits puis les menaces

> statut : fait · origine : J-2026-12-26-AK · après : T-0182, T-0183 · lu : backlog@2ad8ac9b · utilisation-début : 13 % @ 2026-12-26T18:50:00Z, 89 % @ 2026-12-28T02:00:00Z · ref : J-2026-12-27-AF · utilisation-fin : 17 % @ 2026-12-28T01:00:00Z, 74 % @ 2026-12-28T14:00:00Z

Les deux touchent `engine/src/nnue.rs` et se mesurent au même rejeu, sans la carte de Théo : ce que coûterait un réseau à couches, puis un réseau à menaces, avec une inférence à la hauteur. Leurs
réponses disent la forme du prochain entraînement long (B-0028). Le premier tient, × 0,88 ; il attend ses matchs. Commencé pendant L-0091, qui attend les runners.

## Revues

### Passe 1 — 2026-12-26

Commits : 6296445d..58a6943c
- Ouvre : rien
