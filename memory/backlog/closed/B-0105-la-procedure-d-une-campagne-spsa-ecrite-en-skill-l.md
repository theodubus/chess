<!-- socle: couche=backlog zone=publique -->
# B-0105 — La procédure d'une campagne SPSA écrite en skill, les plages contrôlées contre la perturbation de départ

> statut : fait · origine : J-2026-12-12-W · lu : backlog@d0e26282 · ref : J-2026-12-15-K

**Le constat** (la revue de L-0033, J-2026-12-12-W) : `tools/README.md`,
« SPSA », annonce que la procédure d'une campagne « deviendra un skill à
la deuxième », et la règle d'`AGENTS.md` le veut ; la deuxième a été
jouée (L-0032), aucun skill n'existe, et rien au backlog ne le portait.
**Vu en usage réel** : J-2026-12-12-C a dû retrouver que la règle des
plages se lit contre la perturbation de **départ**, 2,66 × `c_fin`, et
non contre `c_fin` ; deux planchers ont été abaissés ce jour-là.
**Le cas revient** : l'état de départ que T-0059 écrit,
`tools/spsa/n19.txt`, remet deux paramètres à moins de leur
perturbation de départ d'une borne — `SINGULAR_MARGIN` à 4 pour un
plancher de 0, la borne de sa définition (4 − 5,32), et
`ASPIRATION_DELTA` à 14 pour un plancher de 4 (14 − 10,64 = 3,36). La
troisième campagne, à l'embarquement du réseau suivant (la règle de
reprise de B-0017), doit les traiter avant son premier job.

Le skill dit la procédure, la mémoire les faits : l'état de départ
relu contre les défauts, les plages contre la perturbation de départ,
le budget, la règle de fin et l'attendu écrits avant, les manches
relevées, le `θ` arrondi et son match (ADR-0043), puis son entrée par
une demande sur les tests (skill `rendre-un-verdict`, « Un `θ` de
SPSA »).

## Satisfait quand

- [x] une campagne SPSA se mène par un skill, que `tools/README.md` nomme à la place de sa promesse
- [x] avant son premier job, chaque plage d'un état de départ est confrontée à sa perturbation de départ, et un paramètre trop près d'une borne y reçoit une décision écrite
