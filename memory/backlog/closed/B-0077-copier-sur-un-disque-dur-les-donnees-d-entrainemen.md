<!-- socle: couche=backlog zone=publique -->
# B-0077 — Copier sur un disque dur les données d'entraînement qui servent encore, avant le 18 janv. 2027

> statut : fait · origine : D-0025 · priorité : haute · pour : humain · lu : backlog@328e7364 · ref : J-2026-11-30-C

Théo, le 23 nov. 2026 : « Pour les donnees d'entraînement qui servent
encore (et uniquement celles ci, on garde pas les donnees par plaisir de
les garder), je les stockerai sur un disque dur, rappelle le moi plus
tard » (D-0025, `disque`). L'agent le lui rappelle à chaque récap, et par
un message programmé au 4 janv. 2027.

Ce qui sert encore (J-2026-11-23-Q), et seulement cela, les tailles des
artefacts compressés lues dans les registres :

| génération | registre | artefacts | taille | expire chez GitHub |
|---|---|---|---|---|
| n° 20 | `tools/n20-jobs.tsv` | 95 | 9,33 Go | 18 janv. 2027 |
| n° 20 (e) | `tools/n20e-jobs.tsv` | 81 | 4,15 Go | 19 janv. |
| n° 21 | `tools/n21-jobs.tsv` | 87 | 9,32 Go | 24 janv. |
| n° 22 | `tools/n22-jobs.tsv` | 335 | 52,04 Go | 29 janv. |

Soit 598 artefacts et 74,85 Go compressés ; décompressées, ~1,2 fois
plus, au rapport relevé en septembre (J-2026-11-18-BD). Ce qui manque sur
la machine de Théo se télécharge de GitHub avant sa date ; ce qu'elle a
déjà se recopie, les comptes du registre (parties, positions) servant à
vérifier la copie. Le n° 20 et (e) ne servent que jusqu'à l'embarquement
du réseau suivant (B-0013) : embarqué avant la copie, ils n'y vont pas.

**Ce que la machine de Théo porte, dit par lui le 29 nov. 2026** : les
dossiers `leela`, `n21` et `n22` (J-2026-11-29-C). Le n° 21 et le n° 22
se recopient entiers, vérifiés contre leurs registres (87 artefacts,
20 634 454 parties, 2 585 295 371 positions ; 335 artefacts,
121 594 517 parties, 14 337 569 022 positions). `leela`, le binpack de
Leela Chess Zero, ne s'y copie pas : aucun travail prévu ne l'emploie,
le réseau qui joue n'en a rien appris, seule l'idée non décidée B-0053 le
reprendrait, et il se retélécharge depuis le Drive que nomme le wiki de
`official-stockfish/nnue-pytorch`. Le n° 20 et (e), absents de sa
machine, ne se téléchargent que si B-0013 n'a rien embarqué au rappel du
4 janv. 2027.

**Le n° 21 et le n° 22 sont copiés, dit par Théo le 29 nov. 2026**
(J-2026-11-29-G) : « Il manquait exactement ceux que tu avait dit, je
les ai téléchargés, maintenant c'est bon et aussi sur mon disque dur »,
en réponse à la commande qui recompte leurs jobs contre leurs
registres. Reste le n° 20 et (e), qui servent tant que B-0013 n'a rien
embarqué : ce besoin se clôt à l'embarquement de N10r10h512 (T-0015) ;
si son match échoue, Théo les télécharge avant le 18 janv. 2027. Le
message programmé au 4 janv. n'existe pas (aucune tâche programmée ne
le porte le 29 nov.) : le rappel se fait à chaque récap.

## Satisfait quand

- [x] chaque génération qui sert encore est sur le disque dur de Théo, ses comptes vérifiés contre son registre (le n° 21 et le n° 22, J-2026-11-29-G ; le n° 20 et (e) ne servent plus depuis l'embarquement de N10r10h512, J-2026-11-30-C)
