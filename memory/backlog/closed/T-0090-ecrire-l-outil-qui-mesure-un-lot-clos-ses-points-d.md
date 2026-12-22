<!-- socle: couche=backlog zone=publique -->
# T-0090 — Écrire l'outil qui mesure un lot clos : ses points de chaque fenêtre, ses appels du modèle, la part prise par le socle et ses refus à classer ; L-0053 le premier lot mesuré

> statut : fait · origine : J-2026-12-21-F · besoin : B-0132 · lu : backlog@0b144aeb · ref : D-0089, J-2026-12-22-BG

Le premier critère de B-0132, au prochain lot (D-0089). Un outil sous
`tools/`, testé, qui lit pour un lot clos ce que ses sessions ont
laissé — la transcription de chaque session (appels du modèle, jetons
d'entrée, lus et écrits en cache, outils appelés, sous-agents), la
trace des hooks du socle (`.git/socle/hooks.log`) et les points de
chaque fenêtre que `socle close` note — et rend : les points de chaque
fenêtre, les appels de la conversation et de chaque sous-agent, la
part de ces appels prise par le socle (ses commandes, ses skills, les
refus de ses hooks), et la liste des refus, chacun à classer à la main
en vraie prise, fausse alerte ou mise en forme.

**Le piège** : les sources locales vivent dans le conteneur, qu'un
changement de session rend. Un lot qui court sur plusieurs sessions ne
se mesure que si chaque session garde les siennes avant de passer la
main, ou si l'outil les relit sur la plateforme (`list_events` des
sessions archivées, à vérifier complet). Pour L-0053, la session qui
l'a commencé en garde un extrait à sa passation.

**Les quotas doublés** par Anthropic du 21 déc. 2026 au 4 janv. 2027
(C-0025@31febc47, J-2026-12-21-AP) : un point de fenêtre y vaut deux fois
plus de jetons ; l'outil le dit pour chaque lot qu'ils touchent, et ne
compare pas des points de part et d'autre de ces dates.

## Fait quand

- [x] l'outil rend, pour L-0053, ses points de chaque fenêtre, ses appels du modèle dans la conversation et chez ses sous-agents, la part prise par le socle et la liste de ses refus ; ses tests le confrontent à une transcription fabriquée dont les comptes sont connus
- [x] les refus de L-0053 classés, chacun avec sa raison, au journal
