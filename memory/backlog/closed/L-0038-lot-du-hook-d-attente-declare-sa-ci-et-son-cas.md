<!-- socle: couche=backlog zone=publique -->
# L-0038 — Lot du hook d'attente déclaré : sa CI et son cas d'auto-test (T-0065, T-0066)

> statut : fait · origine : J-2026-12-15-H · lu : backlog@6a69a93c · après : T-0065, T-0066 · utilisation-début : 5 % @ 2026-12-15T17:00:00Z, 37 % @ 2026-12-21T14:00:00Z · ref : J-2026-12-15-I · utilisation-fin : 33 % @ 2026-12-15T17:00:00Z, 41 % @ 2026-12-21T14:00:00Z

Le hook d'attente de D-0074, que Théo a déclaré dans les réglages de
Claude Code (`4d46c8f`, D-0079) : T-0065 se clôt quand la CI de la
branche qui porte son commit passe ; T-0066 ajoute à
`tools/verify-hooks.sh` le cas qui exige cette déclaration, et ne se
relit qu'avec elle. Il durcit un garde-fou sans en poser : relu par
l'agent lui-même (`socle-review`), le changement tenant en quelques
lignes.

## Revues

### Passe 1 — 2026-12-15

Commits : 5ff3739..1faf383

- Ouvre : rien
