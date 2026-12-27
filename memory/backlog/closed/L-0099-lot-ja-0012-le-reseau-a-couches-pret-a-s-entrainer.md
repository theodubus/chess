<!-- socle: couche=backlog zone=publique -->
# L-0099 — Lot JA-0012 : le réseau à couches prêt à s'entraîner, seul ou avec les menaces

> statut : fait · origine : J-2026-12-27-X · après : T-0193 · lu : backlog@7f088f1b · utilisation-début : 1 % @ 2026-12-27T19:00:00Z, 68 % @ 2026-12-28T14:00:00Z · ref : ce commit · utilisation-fin : 20 % @ 2026-12-27T19:00:00Z, 71 % @ 2026-12-28T14:00:00Z

Une seule tâche, sur `engine/src/nnue.rs` et `tools/nnue-train` ensemble, puis T-0184 dès que ses verdicts sont lus. La carte de Théo se libère le 27 déc. vers 20 h 45 : ce code est ce qui manque pour lui proposer le prochain réseau.

## Revues

### Passe 1 — 2026-12-27

Commits : e2cc2e27..da77c56d + arbre de travail 903ee2e41e4d

Dossier refait avant d'être relu.
- Ouvre : rien

### Passe 2 — 2026-12-27

Commits : e2cc2e27..a8e64e1b

L-0099 et L-0100 relus ensemble.
- Bloquant : `tools/candidat-reseau.py` ne relisait plus une architecture à couches une fois `cargo fmt` passé
- Bloquant : `confrontation=test` recopie une colonne du moteur en `i16` quand le candidat joue à huit bits
- Ouvre : rien
