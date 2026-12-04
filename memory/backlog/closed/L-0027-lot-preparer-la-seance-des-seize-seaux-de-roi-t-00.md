<!-- socle: couche=backlog zone=publique -->
# L-0027 — Lot L-0027 : préparer la séance des seize seaux de roi (T-0044)

> statut : fait · origine : J-2026-12-04-AA · après : L-0026, T-0044 · lu : backlog@17dfac7b · utilisation-début : 1 %, 39 % · ref : ce commit · utilisation-fin : 66 %, 48 %

Une seule tâche, T-0044 : la séance des seize seaux de roi prête pour la
carte de Théo, libre le dimanche 6 déc. après-midi (J-2026-12-04-Z),
selon le skill `preparer-une-seance`. Elle touche `engine/src/nnue.rs`
(la disposition `KING_BUCKETS_16` et ses tests, l'architecture qui joue
inchangée), `tools/nnue-train` (la confrontation des seaux au code de
bullet), un script de séance neuf sous `tools/`, `tools/README.md`, et
pose la tâche `pour : humain` du mode d'emploi. Aucun réseau n'est
entraîné dans le lot : la séance est lancée quand Théo le dit.

## Revues

### Passe 1 — 2026-12-04

Commits : af8acae..959271e

- Bloquant : une relance effaçait le réseau que l'entraîneur avait refusé au bout de ~18 h, et ses points de sauvegarde — rangé « pour le backlog » par le relecteur, reclassé bloquant : il perd des données
- Ouvre : rien
