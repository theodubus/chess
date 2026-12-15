<!-- socle: couche=backlog zone=publique -->
# T-0060 — Écrire le skill d'une campagne SPSA, de la reprise au verdict, depuis les deux campagnes jouées

> statut : fait · origine : J-2026-12-12-W · besoin : B-0105 · lu : backlog@d0e26282 · ref : ce commit

Un commit : le `SKILL.md` d'un skill neuf du projet, écrit depuis les
deux campagnes jouées (J-2026-12-02-I à J-2026-12-03-B pour la
première, J-2026-12-12-C à J-2026-12-12-N pour la seconde), sans en
recopier les faits ; la phrase de `tools/README.md` qui le promettait,
récrite pour le nommer ; une entrée au journal qui le dit. Le contrôle
des plages contre la perturbation de départ y est une étape, et le cas
de `SINGULAR_MARGIN` et d'`ASPIRATION_DELTA` dans l'état actuel s'y lit
en exemple.

## Fait quand

- [x] le skill existe, avec son en-tête `name` et `description`, et `tools/README.md` le nomme
- [x] il fait confronter chaque plage à 2,66 × `c_fin` avant le premier job, et le dit pour les deux paramètres de l'état actuel
