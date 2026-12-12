<!-- socle: couche=backlog zone=publique -->
# B-0104 — Jouer la deuxième campagne SPSA, sur N10r16h512

> statut : fait · origine : J-2026-12-12-A · lu : backlog@526a1a03 · ref : J-2026-12-12-X

La règle de reprise de B-0017 (« La règle de reprise à chaque réseau
embarqué ») l'ouvre à l'embarquement de N10r16h512 (J-2026-12-12-A),
et D-0067 la lance pendant les jours sans la carte, côte à côte avec la
série de force de B-0096. **Sa forme est celle de la première**, pour
que les deux se comparent : les treize paramètres de
`tools/spsa/n19.txt`, partis des défauts du moment (le `θ` de D-0057),
leurs plages et leurs perturbations de fin inchangées, sauf une plage
dont le départ tient à moins d'une perturbation d'une borne
(`SINGULAR_MARGIN`, à 5 pour un plancher de 3 et un `c_fin` de 2), qui
se réexamine avant de lancer ; les mêmes hyperparamètres ; 16 000 paires
à `8+0,08`, huit manches de dix jobs. La règle de fin, l'attendu et le
budget s'écrivent avant, comme en J-2026-12-02-I. Son verdict : le `θ`
par `reglages_candidat` (ADR-0043), douze jobs de 2 800 parties à
`8+0,08` contre `main`. **Ce qu'elle mesure en plus** : le déplacement
de chaque paramètre depuis son départ, en `c_fin`, comparé à celui de
la première — ce qu'un réglage garde d'un réseau au suivant. B-0100, la
marge du test de l'extension négative, se traite avec elle.

## Satisfait quand

- [x] la campagne est jouée, sa forme, son budget, sa règle de fin et son attendu écrits avant le premier job
- [x] le déplacement de chaque paramètre est comparé à celui de la première campagne, au journal
- [x] le `θ` a son verdict à `8+0,08` contre `main` : il entre dans les défauts par une demande sur les tests qui les figent, ou F-0010 porte la borne
