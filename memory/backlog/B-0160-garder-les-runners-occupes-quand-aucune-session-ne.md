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

**Les journaux de match** se gardent assez : celui du 2 octobre se lit encore le 25 décembre, 84 jours après.

## Modèle de menace

La file (`tools/file-des-matchs.py`) lance des jobs sans que personne regarde, avec un jeton qui peut lancer et couper tout workflow et ouvrir
des issues. Ce qui peut mal tourner, et ce qui l'arrête :

| la menace | ce qui l'arrête |
|---|---|
| elle relance sans fin des jobs qu'elle ne reconnaît pas (le titre des runs change, GitHub tarde) | le titre éprouvé contre `match.yml` ; un tour attend de voir ses jobs ; sinon l'issue « arrêt général », retentée cinq fois, qui retient la suite ; sans elle, un de ses jobs au titre étranger, tant qu'il tourne, retient les tours d'après, qui la rouvrent |
| deux tours lancent les mêmes jobs | un seul tour à la fois (`concurrency`), et la même attente |
| une liste tronquée de l'API fait compter trop peu | chaque liste est comptée contre le total qu'elle annonce ; en deçà, le tour refuse |
| un job coupé par son plafond repart sans fin | tout ce qui n'est pas un succès arrête le match |
| des parties perdues au temps continuent de remplir un match | le journal de chaque job fini se lit ; une anomalie, ou un journal sans résultat, arrête le match |
| un second regard de trop, ou lu trop tôt | calculé par `tools/mettre-en-commun.sh`, sur les douze premiers, tous finis ; vingt-quatre jobs au plus |
| le code d'un candidat, qui joue dans `match.yml`, lance ou coupe des workflows | le jeton de ce job ne fait que lire ; le tour se demande d'un job à part, qui n'exécute aucun code du dépôt |
| une liste de l'API bouge pendant qu'on la lit, et chaque push coûte un tour | elle se relit deux fois, à dix secondes, avant le refus |
| un étranger, le dépôt étant public | la file ne se lit que dans `main` ; une issue ne la retient que de la main de Théo ou d'un robot installé ; chaque champ a sa forme, et passe à l'API en JSON, jamais par le shell |

**Ce qu'elle laisse passer** : un match mal conçu, qu'elle joue comme écrit ; une manche SPSA qui n'a pas encore ouvert ses jobs, comptée pour un,
donc jusqu'à huit jobs au-delà de seize ; un tour qui échoue, qui se voit dans l'onglet Actions sans ouvrir d'issue. Si l'API se tait longtemps, rien
ne part : elle échoue vers des runners vides, jamais vers des jobs en trop.

## Satisfait quand

- [x] la forme est tranchée avec Théo, au journal (D-0117)
- [x] des matchs partent et s'enchaînent vingt-quatre heures sans qu'aucune session tourne, seize places au plus, sans doublon (J-2026-12-26-AO : des sessions ont tourné, elles n'ont lancé aucun des 166 jobs)
- [x] un match dont un job rend une anomalie s'arrête seul, éprouvé sur un cas fabriqué (T-0166)
- [ ] au 3 janvier, la file porte au moins trois jours de matchs écrits d'avance, ou le journal dit pourquoi moins
