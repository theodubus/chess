<!-- socle: couche=backlog zone=publique -->
# T-0037 — candidat-reseau.py échoue avant d'écrire sur une option ou une valeur qu'il ne prend pas en charge, et part de l'architecture en place

> statut : fait · origine : J-2026-12-04-C · besoin : B-0072 · lu : backlog@fbf84ded · utilisation-début : 43 %, 6 % · ref : J-2026-12-04-E

Un commit de `tools/candidat-reseau.py` et de son test : toute option
inconnue, et toute valeur de `seaux` ou de `largeur` que le script ne
sait pas écrire, le fait échouer avant d'écrire un fichier ; `largeur`
et `seaux` se lisent dans l'architecture que porte le code en place
(`engine/src/nnue.rs`), au lieu de supposer `HIDDEN = 256` et dix seaux.
Le premier besoin de JA-0004 : sans lui, les candidats de B-0020, B-0021
et B-0022 sortent de son domaine sans qu'il le dise.

## Fait quand

- [x] une option inconnue, ou une valeur de `seaux` ou de `largeur` qu'il ne prend pas en charge, fait échouer le script avant toute écriture, et un test le montre sur une copie du dépôt
- [x] `largeur` et `seaux` partent de l'architecture en place, quelle qu'elle soit, et un test le montre sur l'architecture embarquée aujourd'hui
- [x] ce test est lancé par `tools/verify.sh` et par la CI
