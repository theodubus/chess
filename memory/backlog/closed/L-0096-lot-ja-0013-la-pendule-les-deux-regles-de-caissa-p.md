<!-- socle: couche=backlog zone=publique -->
# L-0096 — Lot JA-0013 : la pendule, les deux règles de Caissa puis sa première campagne SPSA

> statut : fait · origine : J-2026-12-27-L · après : T-0188, T-0190 · lu : backlog@6a96f064 · utilisation-début : 27 % @ 2026-12-27T14:00:00Z, 61 % @ 2026-12-28T14:00:00Z · ref : J-2027-01-01-C · utilisation-fin : 46 % @ 2027-01-01T17:30:00Z, 88 % @ 2027-01-03T20:00:00Z

Les deux touchent la pendule, `deadlines_ms` et les douces d'`engine/src/search.rs`, dans des commits révoqués aussitôt :
- **T-0188** : l'écart à la racine se ferme sans match ; le retard à la pendule a le sien, en fin de file ;
- **T-0190** : la pendule en réglages fins, puis une campagne SPSA, une fois jugé le `θ` de T-0179, qui fait sa base.

## Revues

### Passe 1 — 2026-12-27

Commits : bb3ad49c..f211fa8a + arbre de travail 21a7590505a5

- Ouvre : rien. Aucun bloquant ; huit constats écartés, dont trois notés : les pertes au temps à lire à chaque manche (J-2026-12-27-O), le test du câblage et les seuils en centièmes si le `θ` entre (T-0190).

### Passe 2 — 2026-12-29

Commits : 89471fb0..2629ec9f

- Bloquant : T-0148 close avec quatre verdicts à venir, que plus aucune tâche ouverte ne portait
- Ouvre : T-0206
