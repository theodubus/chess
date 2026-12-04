<!-- socle: couche=backlog zone=publique -->
# T-0041 — match.yml donne les tables au candidat, la chaîne partagée avec classes.yml

> statut : fait · origine : J-2026-12-04-J · après : T-0038 · besoin : B-0058 · lu : backlog@c73946d7 · utilisation-début : 15 %, 34 % · ref : ce commit

ADR-0047@60cc8394, point 8 : l'effet se mesure par `match.yml`, contre
notre jumeau, qui doit pouvoir donner les tables au seul candidat. La
chaîne de `classes.yml` — le miroir, le cache, `tbcheck` confronté aux
listes de `syzygy1/tb` à `0bb8aee`, la sonde qui exige un `tbhits` non
nul — se partage au lieu de se recopier. Indépendante du code du moteur :
elle peut se faire avant T-0040, et s'éprouve alors sur un candidat qui
ne déclare pas `SyzygyPath` (le refus).

## Fait quand

- [x] `match.yml` a une entrée qui donne les tables 3-4-5 au seul candidat (aucune par défaut), le même commit admis des deux côtés quand elle diffère
- [x] la chaîne des tables vit à un seul endroit, que `classes.yml` et `match.yml` emploient, et `classes.yml` rend après le changement ce qu'il rendait avant (un essai)
- [x] le job refuse, avant de jouer, un candidat qui ne déclare pas `SyzygyPath` ou rend un `tbhits` nul à la sonde, et un essai le montre
- [x] `tools/README.md` le documente ; un script neuf est nommé avec son extension là où `outillage_documente.rs` le cherche

## Modèle de menace

Écrit le 4 déc. 2026, avant le commit du code, pour la revue du lot.
**Le refus que pose T-0041** dans `match.yml`, tables demandées au
candidat, est de la famille de celui des fils : un moteur ignore en
silence une option qu'il ne connaît pas, et un match qui croit mesurer
les tables rendrait zéro, lisible comme un verdict.

**Ce qu'il arrête**, avant la première partie :

- un candidat qui ne déclare pas `SyzygyPath` (un commit d'avant T-0040,
  ou la révocation) : refusé avant le téléchargement des tables ;
- un candidat qui la déclare sans sonder — un dossier mal chargé, un
  chargeur cassé, un sondage coupé : `tbhits` nul sur la position
  d'essai à six pièces, dont une prise mène à cinq ;
- des tables corrompues ou incomplètes, d'un cache ou du miroir : chaque
  fichier recalculé et confronté à la liste de l'auteur, 290 `OK!`
  attendus deux fois, à chaque job.

**Ce qu'il laisse passer**, gardé ailleurs ou mesuré ensuite :

- un sondage qui rend un verdict faux : les tests du moteur le
  confrontent à `shakmaty-syzygy` (T-0039, T-0040) ;
- un candidat qui sonde à l'essai mais peu en partie (une condition trop
  étroite) : T-0042 le mesure en vraies parties ;
- la référence ne reçoit jamais les tables : par construction, aucune
  option ne lui est passée, et ce n'est pas un refus ;
- un `tbhits` annoncé sans sondage réel : hors de portée d'une sonde en
  boîte noire.

**Le cache a désormais deux écrivains**, `classes.yml` et `match.yml`,
sous la même clé, qui nomme le commit de l'auteur : le modèle de B-0092
(« une clé que seul ce workflow écrit ») ne vaut plus mot pour mot, mais
aucun chemin ne s'ouvre. Les deux passent par le même `preparer`, qui ne
télécharge que les noms des listes de l'auteur dans un `/tmp/syzygy`
neuf, et rien n'y écrit entre la restauration et la sauvegarde
(revue de L-0026).
