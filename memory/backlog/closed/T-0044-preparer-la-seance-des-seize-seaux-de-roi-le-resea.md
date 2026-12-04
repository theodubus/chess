<!-- socle: couche=backlog zone=publique -->
# T-0044 — Préparer la séance des seize seaux de roi : le réseau, ses données, ses attendus, le script éprouvé au bac à sable

> statut : fait · origine : J-2026-12-04-Y · besoin : B-0020 · lu : backlog@ead0b940 · utilisation-début : 1 %, 39 % · ref : ce commit

La part de B-0020 que l'agent mène sans la carte de Théo, selon le skill
`preparer-une-seance` : tout ce qu'il faut pour que la séance se lance
sans surveillance le jour où la carte est libre : **le dimanche 6 déc.
2026 après-midi** (T-0045, J-2026-12-04-Z), d'où l'échéance, prête avant
dimanche midi. Un seul levier
contre sa base, le nombre de seaux de roi ; une architecture neuve, donc
la mise à jour incrémentale confrontée au recalcul et les indices
confrontés au code de bullet avant de demander la carte. Les données
choisies dans les registres, leur expiration (F-0005) avant la date de
la séance. À l'embarquement, `engine/tests/candidat_reseau.rs` tombera,
et sa correction demande la validation de Théo (J-2026-12-04-F) : la
demande se prépare avec la séance.

## Fait quand

- [x] la séance est écrite : le réseau, sa base, ses données (générations, jobs, comptes attendus), la recette, l'ordre, les attendus et la suite (sonde des marges, match et critère)
- [x] l'architecture à seize seaux est confrontée au recalcul sur des parties entières et à l'entraîneur, au code de bullet épinglé
- [x] `tools/nnue-train` compile avec `--locked` et passe ses tests contre le runtime factice
- [x] le script de la séance est éprouvé au bac à sable : la séance entière, une panne simulée et sa relance
- [x] le mode d'emploi de Théo est écrit dans une tâche `pour : humain` neuve, lancer la séance : la commande, sa durée attendue, ce qu'il doit voir
