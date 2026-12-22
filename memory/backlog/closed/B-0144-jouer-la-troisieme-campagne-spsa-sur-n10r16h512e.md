<!-- socle: couche=backlog zone=publique -->
# B-0144 — Jouer la troisième campagne SPSA, sur n10r16h512e

> statut : fait · origine : J-2026-12-21-AE · lu : backlog@e43798d0 · ref : B-0017, B-0104, F-0007, F-0008, F-0010, J-2026-12-22-BE

La règle de reprise de B-0017 (« La règle de reprise à chaque réseau
embarqué ») l'ouvre à l'embarquement de n10r16h512e (J-2026-12-21-AE) :
la deuxième campagne, sur N10r16h512, a déplacé ses paramètres et
gagné son match (+2,11 ± 1,73, J-2026-12-12-N), donc la suivante suit
le réseau d'office. Son facteur des marges est sondé (J-2026-12-21-G,
2,85, F-0008). **Sa forme est celle des deux premières**, pour que les
trois se comparent : les treize paramètres de `tools/spsa/n19.txt`,
partis des défauts du moment (le `θ` de D-0070), leurs plages et leurs
perturbations de fin inchangées, sauf une plage dont le départ tient à
moins d'une perturbation d'une borne, qui se réexamine avant de lancer ;
les mêmes hyperparamètres ; 16 000 paires à `8+0,08`, huit manches de
dix jobs (skill `mener-une-campagne-spsa`). La règle de fin, l'attendu
et le budget s'écrivent avant. Son verdict : le `θ` par
`reglages_candidat` (ADR-0043), douze jobs de 2 800 parties à `8+0,08`
contre `main`. **Ce qu'elle mesure en plus** : le déplacement de chaque
paramètre depuis son départ, en `c_fin`, comparé à celui des deux
premières — ce qu'un réglage garde d'un réseau au suivant, quand le
réseau ne change que de recette.

**Avant toute autre mesure d'un réglage de recherche sur n10r16h512e**
(B-0017) ; une technique neuve, comme celle de B-0108, n'en est pas un.

## Satisfait quand

- [x] la campagne est jouée, sa forme, son budget, sa règle de fin et son attendu écrits avant le premier job
- [x] le déplacement de chaque paramètre est comparé à celui des deux premières campagnes, au journal
- [x] le `θ` a son verdict à `8+0,08` contre `main` : il entre dans les défauts par une demande sur les tests qui les figent, ou F-0010 porte la borne
