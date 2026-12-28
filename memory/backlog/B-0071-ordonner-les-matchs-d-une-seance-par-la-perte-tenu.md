<!-- socle: couche=backlog zone=publique -->
# B-0071 — Ordonner les matchs d'une séance par la perte tenue à l'écart

> statut : ouvert · origine : J-2026-11-18-CN · priorité : basse · lu : backlog@6e7fa681 · ref : J-2026-12-21-AL

**Retenue au tri de B-0065** (T-0094, J-2026-12-21-AL) : retenue : le test ne coûte qu'une ligne écrite avant chaque match de séance, et un point de plus par séance ; déclencheur : la prochaine séance de plusieurs réseaux (JA-0004, B-0148) : l'ordre prédit par la perte s'écrit avant leurs matchs.

Le 29 oct. 2026, les six réseaux de C2c — pas final, taille de lot,
premier demi-coup gardé, à données, perte et architecture fixées — se
sont rangés par leur perte tenue à l'écart, sur les données de leur
étiqueteur, exactement comme par leurs matchs ; une prédiction écrite
avant le dernier verdict a tenu (J-2026-11-18-CN). Au hasard, six points
se rangent ainsi une fois sur 720. La perte ne range pas ce qui change la
cible elle-même, le poids du résultat ou l'exposant de la perte, et ne
dit jamais l'échelle d'un écart (`AGENTS.md`, « cette valeur d'évaluation
est meilleure »). Inférence de l'agent, confiance faible : si elle range
aussi des architectures à données fixées, une séance de plusieurs réseaux
lancerait d'abord le match du premier de l'ordre, quatre minutes de
runner pour ordonner des heures de match ; jamais un verdict. Son test le
moins cher : les pertes de N10r10h512 et de N10h512, et l'ordre qu'elles
prédisent, écrits avant leur match. Il ne coûte presque rien et ne se
reprend pas après coup : l'agent l'a mis dans B-0012 le 18 nov. 2026, sans
attendre B-0065. Un seul couple de réseaux vaut un point, à une chance
sur deux au hasard ; la décision de la règle en demande davantage.

**Le premier point, relevé le 29 nov. 2026** (J-2026-11-29-D) :
l'ordre prédit avant le match (J-2026-11-28-G), N10r10h512 devant
N10h512, à une architecture près — dix seaux de roi contre quatre, à
données fixées —, a tenu : +9,62 ± 3,22 à `8+0,08`. Un point, une
chance sur deux au hasard ; la décision de la règle reste à prendre.

**Deux points de plus, tenus** : n10r16h512g devant n10r16h512g400, −4,61 ± 2,65 (J-2026-12-26-S), et n10r16h768g400 devant n10r16h512g400,
+9,10 ± 2,67 (J-2026-12-27-AE). Trois sur trois.

**Le quatrième, manqué** : les seize sorties prédites devant leur base d'un cheveu, −0,000022, perdent 9,68 ± 2,70 (J-2026-12-28-B). Leur premier seau n'avait rien appris, et la perte ne le voit pas : ses positions passent le même filtre que l'entraînement.

## Satisfait quand

- [ ] l'agent a décidé de la tester ou de l'abandonner, marge contre coût (D-0021)
- [ ] si testée : l'ordre prédit avant les matchs d'une séance, confronté à leurs verdicts, et la règle écrite au skill `preparer-une-seance` ou abandonnée
