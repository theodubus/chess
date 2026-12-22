<!-- socle: couche=demandes zone=publique -->
# D-0096 — Abandonner trois besoins de la réserve : le serveur OpenBench (B-0027), l'option MultiPV (B-0061) et la variation du jeu face aux mêmes coups (B-0064) ?

> date : 2026-12-21

## Décision demandée

Abandonner, chacun avec sa raison écrite, trois besoins mis de côté qui ne rapportent pas d'Elo ou que rien ne déclenchera : le serveur OpenBench, l'option MultiPV et la variation du jeu face aux mêmes coups.

## Contexte

**Le projet.** chess, alias ShallowRed, est ton moteur d'échecs en Rust, qui parle le protocole UCI aux interfaces, avec son interface web ; le but écrit est le meilleur Elo possible, sans plancher, à toutes les cadences classiques. Chaque changement se mesure par un match entre deux versions sur les machines de GitHub.

**Le chantier.** Le 21 décembre, tu as retenu la première suggestion de la revue de cap (le relecteur qui juge si le travail va vers le but) : trier enfin les idées jamais décidées, et donner à chaque besoin de la « réserve » un déclencheur qui arrive vraiment. La réserve, ce sont les besoins rangés hors de tout jalon (les étapes qui ordonnent le travail) ; trente-cinq y attendaient, dont dix-sept idées. Le 18 novembre, tu avais dit que l'agent tranche lui-même chaque idée, marge contre coût, et ne te demande que ce qui t'engage.

**La question.** Le tri est fait : quatorze idées retenues, chacune avec son déclencheur, une abandonnée (un banc de vitesse au réseau, que le rejeu remplace) ; les autres besoins de la réserve ont chacun le leur. Trois restent sans déclencheur honnête, et deux sont tes propositions : l'abandon te revient.

Le détail, besoin par besoin :

- **Le serveur OpenBench** : un serveur qui enchaîne matchs, tests séquentiels et campagnes SPSA (l'optimisation automatique des réglages par perturbations) sans relève à la main. Tu en avais validé l'approche le 29 octobre, le serveur sur ton mini-PC, et son déclencheur, le 12 novembre : après la première campagne SPSA. Deux campagnes ont tourné depuis sur les workflows des runners de GitHub (`spsa.yml`, `match.yml`), sans lui, et la troisième s'y prépare (B-0144). Il ne se reprendrait que si cet outillage butait, ce qui n'arrive pas ; il demanderait ton mini-PC, son adresse publique et sa sauvegarde.
- **L'option MultiPV** : rendre les k meilleures lignes au lieu d'une, pour l'analyse. Tu l'as proposée le 2 octobre, « pas tout de suite ». Elle ne rapporte aucun Elo ; son coût, ~50 lignes de la couche UCI et leurs tests, l'arbre inchangé à `MultiPV 1`. Aucun travail de l'interface ne l'attend.
- **La variation du jeu** : ta question du 28 octobre, « face à des mêmes coups, le bot joue la même chose ». Vrai à un fil, table vidée, profondeur fixée ; sous pendule, les aléas de la machine l'atténuent déjà, et une liste de classement impose ses ouvertures. Une fonction de jeu, sans Elo ; notée « à décider par Théo » en novembre, jamais posée.

## Éléments cités

- B-0027@397d98e2 — le besoin du serveur OpenBench, en réserve depuis que les campagnes tournent sans lui.
- B-0061@c2918bb4 — le besoin de l'option MultiPV, une option d'analyse proposée par toi le 2 octobre.
- B-0064@a1823066 — le besoin de faire varier le jeu face aux mêmes coups, ta question du 28 octobre.
- B-0065@4505f205 — le besoin du tri des idées non décidées et de la réserve, que ce lot mène.
- T-0094@bcfc8ca2 — la tâche de ce tri, qui se clôt quand chaque besoin a son déclencheur ou sa demande.
- B-0144@2c4d11de — la troisième campagne SPSA, sur le réseau embarqué ce 21 décembre, qui tournera sur les runners.

## Où regarder

- [B-0027](https://github.com/theodubus/chess/blob/883d2c042848d73047ae2dab582178179b3011ff/memory/backlog/B-0027-automatiser-la-mesure-par-un-serveur-openbench.md) : vérifier que son déclencheur, la première campagne SPSA, est passé sans qu'il serve.
- [B-0061](https://github.com/theodubus/chess/blob/883d2c042848d73047ae2dab582178179b3011ff/memory/backlog/B-0061-ajouter-l-option-multipv.md) : ce qui avait été écrit avant d'écrire une ligne.
- [B-0064](https://github.com/theodubus/chess/blob/883d2c042848d73047ae2dab582178179b3011ff/memory/backlog/B-0064-faire-varier-le-jeu-du-moteur-face-aux-memes-coups.md) : ta question d'origine.

## Options

- **Abandonner les trois** : chacun passe « abandonné » avec sa raison, et garde son fichier. Effort nul ; risque nul pour la force ; réversible, un besoin abandonné se rouvre d'un mot.
- **En garder un ou plusieurs** : dis lesquels, et ce qui doit le déclencher (une date, un événement, ta demande). Effort nul ; il reste en réserve avec ce déclencheur.

## Conséquences

- Si tu valides : les trois sont abandonnés, avec leur raison, et le tri de la réserve se clôt.
- Si tu refuses : les trois restent en réserve, avec « à la demande de Théo » pour déclencheur, et rien ne les reprend sans toi.
- Sans réponse : ils restent en réserve, marqués proposés à l'abandon par cette demande ; rien d'autre n'attend ta réponse.

## Recommandation

Abandonner les trois. Vérifié : deux campagnes SPSA et tous les matchs depuis octobre ont tourné sur les runners sans serveur ; MultiPV et la variation ne changent aucun coup joué en match, donc aucun Elo. Supposé : qu'aucune interface ni usage à venir ne demandera MultiPV ; si l'interface web en a besoin un jour, le besoin se rouvre.

## Réponses possibles

- `valider` — les trois besoins sont abandonnés, chacun avec sa raison.
- `refuser` — les trois restent en réserve, déclenchés par ta seule demande.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
