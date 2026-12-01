<!-- socle: couche=backlog zone=publique -->
# B-0092 — Le banc de classes.yml donne les tables de finales à 3, 4 et 5 pièces, comme la CCRL

> statut : fait · origine : J-2026-12-01-H · lu : backlog@4cd63cae · ref : J-2026-12-01-U

La liste 40/15 de la CCRL est jouée avec les tables de finales à 3, 4 et
5 pièces à la disposition des moteurs (l'en-tête de
`memory/archives/ccrl-4015-open-source-1cpu-2026-11-27.txt`) ; le banc
de `.github/workflows/classes.yml` n'en donne à personne. Lu dans les
sources, à leur tag, le 1er déc. 2026 : Texel 1.12 sait les sonder
(options `SyzygyPath` et `GaviotaTbPath`), Stockfish 19 aussi ; akimbo,
Willow, Demolito, Mr Bob, Cadie et Simbelmyne non. Un moteur qui les
sonde à la CCRL joue ici plus faible que sa note, et notre estimation
contre lui monte : c'est le sens du désaccord de la première vague
(J-2026-12-01-H), où Texel et Stockfish 19 placent le moteur ~65 plus
haut qu'akimbo. L'ampleur n'est pas connue, et rien ne dit qu'elle
explique tout l'écart. L'étalonnage prévu, Mr Bob contre Demolito, ne le
verrait pas : aucun des deux ne les sonde.

**La spécification**, à trancher par sa tâche : les tables Syzygy à
3, 4 et 5 pièces données aux adversaires qui savent les sonder, comme à
la CCRL ; notre moteur, qui ne les sonde pas (B-0058), joue sans, comme
il le ferait là-bas. Un étalonnage entre un moteur qui les sonde et un
qui ne les sonde pas, de notes voisines (Texel contre akimbo, 3 480
contre 3 473), dit avant et après si elles comptent.

## Modèle de menace

**Écrit après le code**, le 1er déc. au soir, sur le constat bloquant de
la revue de L-0013 (J-2026-12-01-V) : le lot pose deux refus, et aucun
n'avait le sien. Ce que chacun arrête et laisse passer, lu dans
`.github/workflows/classes.yml`, dans le source de `tbcheck`
(`syzygy1/tb`, `0bb8aee`) et dans celui de fastchess (`60d7a7a`).

*Le contrôle des tables*, à chaque job, cache ou non : le job échoue si
`tbcheck` ne rend pas autant de `OK!` que la liste de l'auteur compte de
fichiers (290), en vérifiant la somme recalculée contre celle que chaque
fichier porte en queue, puis cette somme contre la liste. *Il arrête* un
fichier tronqué, corrompu ou altéré, venu du miroir ou du cache ; un
fichier absent ; un fichier sans somme en queue. *Il laisse passer* des
fichiers en trop dans `/tmp/syzygy`, que les moteurs recevraient sans
vérification : ils ne pourraient venir que du cache, sous une clé que
seul ce workflow écrit, après ce contrôle. *Sa confiance* repose sur
`syzygy1/tb` au SHA épinglé par `TB_SHA`, servi par GitHub : les listes
et l'outil qui vérifie viennent de là.

*La sonde* : un moteur qui déclare `SyzygyPath` doit rendre un `tbhits`
non nul sur une position à six pièces dont une prise mène à cinq, sinon
le job échoue avant de jouer. *Elle arrête* un moteur qui déclare
l'option sans savoir lire les tables données, ou un chemin qui ne les
porte pas. *Elle laisse passer* un moteur qui sonde à l'essai mais pas en
partie : rien ne le voit (fastchess n'avertit, `Warning; X doesn't have
option Y`, `app/src/engine/uci_engine.cpp`, que d'une option non
déclarée) ; et un moteur qui sait les sonder sous une autre option
(`GaviotaTbPath`), qui ne les reçoit pas, et que le résumé range parmi
ceux qui ne les reçoivent pas. *Son diagnostic* : un moteur qui n'écrit
aucun `tbhits` fait sortir la commande qui les compte avant le message
d'erreur, sous `set -euo pipefail` ; le refus tient, son message manque
(écarté à la revue, J-2026-12-01-V).

## Satisfait quand

- [x] chaque adversaire qui sait sonder les tables les reçoit dans `.github/workflows/classes.yml`, et son résumé le dit — `891153e`, essais 46614469348 et 46615337024 (J-2026-12-01-P)
- [x] un étalonnage entre un moteur qui les sonde et un qui ne les sonde pas retrouve, avec elles, l'écart de la liste dans sa marge, ou l'écart qu'il ne retrouve pas est nommé — Texel contre akimbo avec les tables, biais −29 ± 36 dans sa marge réalisée, nommé dans F-0011 (J-2026-12-01-U)
