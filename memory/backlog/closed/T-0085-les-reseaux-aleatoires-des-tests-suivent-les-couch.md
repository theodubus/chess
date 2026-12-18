<!-- socle: couche=backlog zone=publique -->
# T-0085 — Les réseaux aléatoires des tests suivent les couches denses d'ARCH : la suite passe sur un binaire à couches

> statut : fait · origine : J-2026-12-18-K · besoin : B-0021 · après : T-0075 · lu : backlog@d1819456 · ref : J-2026-12-18-K

Vu en préparant le candidat de T-0082, et par la revue de L-0048 (ses
constats 1 et 2) : `ARCH.layers` posé, treize tests de la bibliothèque
et un test d'intégration tombaient, les réseaux aléatoires des tests et
le réseau écrit à la main d'`evalfile_et_eval_de_bout_en_bout` n'ayant
pas de couches denses ; et, n10r16h512l embarqué, trois des sept tests
de `tools/candidat-reseau.py`, sa sortie gardant la confrontation
refusée à l'ancien format. Le livrable : des aides de test qui suivent
`ARCH`, couches comprises, sans rien changer aux réseaux des tests tant
que le binaire n'en a pas.

## Fait quand

- [x] `random_file` écrit un réseau aléatoire de l'architecture du binaire, couches denses comprises, aux mêmes octets qu'avant sans couches ; un test charge et évalue sa branche à couches dès `main`
- [x] la suite entière, critères d'acceptation compris, passe sur `main` et sur le candidat à couches, n10r16h512l embarqué
