<!-- socle: couche=backlog zone=publique -->
# L-0081 — Lot JA-0009 : la file des matchs qui se lance seule depuis GitHub

> statut : fait · origine : D-0117 · après : T-0166 · lu : backlog@c7701651 · utilisation-début : 54 % @ 2026-12-25T10:50:00Z, 39 % @ 2026-12-28T14:00:00Z · ref : J-2026-12-26-AO · utilisation-fin : 28 % @ 2026-12-26T18:50:00Z, 91 % @ 2026-12-28T02:00:00Z

T-0166 seule : `tools/file-des-matchs.py`, ses tests, sa file `tools/file-des-matchs.toml` et `.github/workflows/file-des-matchs.yml`. Rien ne
change dans le moteur. Le modèle de menace est dans B-0160. Le lot se clôt après vingt-quatre heures de matchs enchaînés sans session.

## Revues

### Passe 1 — 2026-12-25

Commits : c4ecfae2..4c2fa98a
- Bloquant : l'attente des jobs lancés épuisait le quota de l'API au onzième jour, et l'arrêt général ne s'ouvrait plus ; corrigé
- Ouvre : rien
