<!-- socle: couche=backlog zone=publique -->
# B-0141 — L'empreinte des quatre systèmes voit un changement d'arrondi d'un réseau à couches : les six positions de binaires.sh n'en voient pas un de la taille de B

> statut : ouvert · origine : J-2026-12-19-I · lu : backlog@ccf9c09c · réserve : ne sert qu'à un réseau à couches embarqué, et l'axe est arrêté (D-0093) ; déclencheur : la réouverture de B-0021, avant tout réseau à couches embarqué · trié : L-0085

Le job « Le même arbre sur chaque système » de la CI compare
l'empreinte de `tools/binaires.sh` : 87 283 nœuds au banc fait main et
six positions au réseau embarqué, à la profondeur 10, nœuds et coup
(ADR-0031). Aucun réseau à couches ne joue, donc elle ne passe pas par
les couches denses (J-2026-12-19-H). **Et même avec un réseau à
couches embarqué, elle ne verrait pas un écart d'arrondi de cette
taille.** Prenons A et A + B de T-0087, deux binaires dont seul diffère
l'ordre de la somme de la troisième couche. Leurs arbres diffèrent de
7 959 nœuds sur les 2 494 positions du corpus de rejeu, et pourtant
`tools/binaires.sh --comparer` rend « même arbre » (J-2026-12-19-I).
Une compilation qui fusionnerait une multiplication et une addition,
ou réordonnerait une somme, sur un seul des quatre systèmes passerait
donc la CI. Elle chercherait alors un autre arbre sous le même nom.

**À faire avant qu'un réseau à couches ne soit embarqué** (B-0021) ;
rien ne presse tant qu'aucun ne joue. Le moyen n'est pas tranché.
L'empreinte pourrait porter les sorties du réseau au bit près sur
quelques centaines de positions, ou plus de positions à moindre
profondeur ; le choix se fait au coût de la CI sur les quatre systèmes.
Le témoin existe : les deux arbres de travail de T-0087, à
reconstruire depuis `03c357e` (A) et `3f473d4` (A + B), n10r16h512l
embarqué.

## Satisfait quand

- [ ] un réseau à couches embarqué, l'empreinte des quatre systèmes distingue deux binaires qui ne diffèrent que par l'ordre d'une somme d'une couche dense, et reste la même entre `x86-64` et `x86-64-v3`
- [ ] la CI la compare sur les quatre systèmes, à un coût mesuré
