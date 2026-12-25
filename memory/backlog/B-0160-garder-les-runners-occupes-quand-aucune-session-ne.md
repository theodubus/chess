<!-- socle: couche=backlog zone=publique -->
# B-0160 — Garder les runners occupés quand aucune session ne tourne : une file des matchs qui se lance seule depuis GitHub, et des candidats écrits d'avance

> statut : ouvert · origine : J-2026-12-25-AC · lu : backlog@b2fd7384

Le quota de Théo passe de double à simple le 3 janvier, puis peut-être de trois comptes à deux fin janvier (J-2026-12-25-AC). La file des
matchs tourne aujourd'hui dans le conteneur d'une session : sans quota, elle s'arrête et les runners se vident. La lecture d'un verdict, elle,
peut attendre.

**La forme, validée par Théo** (D-0117) :
1. **Un workflow planifié** lit la file, versionnée dans `main`, compte les jobs en cours, balayage de mutation compris, et lance les suivants
   dans la limite de seize (D-0004). La file du conteneur disparaît : une seule tourne.
2. **Le second regard d'ADR-0054 se lance seul** : sa règle est écrite d'avance et calculée par `tools/mettre-en-commun.sh --regard`.
3. **Il s'arrête sur un match douteux** : un job en échec, une perte au temps ou une autre anomalie sort ce match de la file et le signale.
   **Il ne fusionne rien et ne rend aucun verdict.** Une ligne de la file le met en pause.
4. **Un stock de candidats écrits**, attendu et critère compris, tant que le quota est double. La file d'aujourd'hui tient moins de 18 h à seize
   places ; T-0148 et T-0152 en ajoutent une vingtaine, ~40 h.

**Le prix du stock** : chaque candidat est mesuré sur une base qui vieillit, et les gagnants se recomposent ensuite sur le `main` du jour. Ce
qui remplit les runners sans dépendre d'une idée neuve : les contrôles à `60+0,6` d'ADR-0055, plus de quatre heures par job.

**À vérifier** : la durée de garde des journaux de match. Qu'un workflow en lance un autre avec le jeton du dépôt est acquis, `spsa.yml` le fait.

## Satisfait quand

- [x] la forme est tranchée avec Théo, au journal (D-0117)
- [ ] des matchs partent et s'enchaînent vingt-quatre heures sans qu'aucune session tourne, seize places au plus, sans doublon
- [ ] un match dont un job rend une anomalie s'arrête seul, éprouvé sur un cas fabriqué
- [ ] au 3 janvier, la file porte au moins trois jours de matchs écrits d'avance, ou le journal dit pourquoi moins
