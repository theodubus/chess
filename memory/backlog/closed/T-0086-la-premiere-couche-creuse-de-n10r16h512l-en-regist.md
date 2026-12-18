<!-- socle: couche=backlog zone=publique -->
# T-0086 — La première couche creuse de n10r16h512l en registres de 256 bits : mesurée au rejeu à arbre identique, son rapport des n/s remesuré

> statut : fait · origine : J-2026-12-18-Y · besoin : B-0140 · lu : backlog@d114ec39 · ref : ce commit

Le premier levier de B-0140 : le code machine de la première couche
creuse (`Dense::first_layer`, `engine/src/nnue.rs`) multiplie une
colonne de seize poids sur 128 bits, quand deux `vpmulld ymm`
suffiraient (J-2026-12-16-P). Le changement garde la somme exacte en
entiers, donc l'arbre : il se mesure au rejeu (skill
`mesurer-l-inference`), le code machine lu d'abord et la puissance
écrite avant, sur le candidat de n10r16h512l (`141d085`, l'arbre où un
réseau à couches joue), jamais par `tools/timing.sh`, le banc évaluant
à la main. Le SIMD reste confiné au module de ADR-0039, confronté en
test à la version scalaire. **Ce qu'il doit rendre pour compter**
(J-2026-12-18-Y) : le réseau à couches ne passe zéro à temps égal
qu'à ~0,85 des n/s du réseau qui joue, contre 0,484 ; ce levier pèse
au plus le tiers du temps d'un nœud.

## Fait quand

- [x] le code machine du produit creux lu avant et après, au journal
- [x] la version vectorisée confrontée en test à la scalaire, au bit près, sur des accumulateurs variés
- [x] le rejeu à arbre identique, l'attendu et la puissance écrits avant ; le temps au journal, et le changement entré seulement s'il en rend
- [x] le rapport des n/s de n10r16h512l au réseau qui joue remesuré au rejeu (`--nps`) avec le code du jour, au journal
