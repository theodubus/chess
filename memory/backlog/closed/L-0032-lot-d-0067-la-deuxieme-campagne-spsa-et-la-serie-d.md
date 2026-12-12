<!-- socle: couche=backlog zone=publique -->
# L-0032 — Lot D-0067 : la deuxième campagne SPSA et la série de force de N10r16h512, côte à côte sur les runners

> statut : fait · origine : J-2026-12-12-B · après : T-0055, T-0057, T-0056, T-0058 · lu : backlog@526a1a03 · utilisation-début : 2 % @ 2026-12-12T08:00:00Z, 63 % @ 2026-12-14T14:00:00Z · ref : J-2026-12-12-Y · utilisation-fin : 44 % @ 2026-12-13T01:50:00Z, 91 % @ 2026-12-14T14:00:00Z

D-0067 : pendant les jours sans la carte de Théo, les runners portent
la deuxième campagne SPSA (B-0104, dix jobs) et la série de force de
N10r16h512 sur le banc vérifié (B-0096, six jobs), seize au plus
(D-0004). Les deux mesurent `main` au réseau embarqué le 12 déc.
(J-2026-12-12-A) ; elles touchent le journal, `tools/spsa/` si l'état
de départ change, F-0010 et F-0011. Les lancements d'abord (T-0055,
T-0057), écrits avant leur premier job ; les relevés ensuite (T-0056,
avec son match de douze jobs, et T-0058). Le lot court sur plusieurs
sessions.

## Revues

### Passe 1 — 2026-12-12

Commits : 32041a74..e5863ae3

Relue par l'agent lui-même, sur le dossier court (aucun code ni test,
l'état de départ de SPSA et la mémoire) : aucun constat.
- Ouvre : rien

### Passe 2 — 2026-12-12

Commits : 3cbc76ef..567e490f

Relue par l'agent lui-même, sur le dossier court (une rustine de
sonde à l'attic, sa ligne au registre, la mémoire), contre la première
case de T-0056 : la case tient, le `θ` et chaque déplacement au
journal, comparés à la première campagne. Un écart de fait, écarté et
corrigé par J-2026-12-12-L, le journal étant en ajout seul :
J-2026-12-12-K comptait quatre positions à 1,000 sous le second `θ` à
la profondeur 9, il y en a trois. Le registre de l'attic, vérifié par
`engine/tests/rustines_attic.rs`.
- Ouvre : rien

### Passe 3 — 2026-12-12

Commits : b721732b..b3a3b0ed

Revue adversariale par un sous-agent sur Opus 5.5 (le script de séance
dépasse 150 lignes) : la sonde élargie rejouée sous θ1 et θ2, ses
colonnes retrouvées au chiffre près ; la mise en commun du verdict
recalculée ; `tools/seance-b23.sh` confronté à celui de C4, au registre
et aux sorties de l'entraîneur. Aucun bloquant, rien pour le backlog ;
six écartés, raisons reprises par l'agent : `fetch` sans `--prune` et
le contrôle de place sur un seul disque, cas imaginés et code de C4
inchangé qui a tourné sans faute ; l'arbre vérifié aux seuls seaux, la
taille du fichier arrêtant l'essai court ; pas de sonde des marges et
400 superlots, choix écrits avant (J-2026-12-12-R, J-2026-12-08-E) ; la
demande sur les tests différée le temps de la sonde, dite avant et
posée depuis (D-0070).
- Ouvre : rien
