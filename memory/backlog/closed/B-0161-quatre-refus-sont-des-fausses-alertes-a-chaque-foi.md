<!-- socle: couche=backlog zone=publique -->
# B-0161 — Quatre refus sont des fausses alertes à chaque fois, sur vingt et un lots : le chemin non développé, le filtre de commit, la fusion et le fichier protégé cité

> statut : fait · origine : T-0153 · pour : socle · lu : backlog@aca36e82 · ref : ce commit

Vingt et un lots mesurés du 21 au 25 déc. 2026, 3 201 appels du modèle : le socle, ses commandes, ses skills et ses refus en prennent 37,6 %,
53,2 % avec la mémoire et les outils de session. Ses 122 refus ont été classés un à un, vraie prise, fausse alerte ou mise en forme.

**Quatre mécanismes n'ont que des fausses alertes**, 51 refus, chacun relancé à l'appel suivant sous une autre forme :

| refus | combien | ce qui se passe à chaque fois |
|---|---|---|
| « écriture par le shell vers un chemin que le hook ne sait pas développer » | 21 | une variable du dossier temporaire (`S=/tmp/… ; for f in a b; do cp x $S/$f; done`), un argument `$1` d'une fonction, une simple lecture, ou, trois fois, un fichier ordinaire du projet nommé par une substitution (`f=$(ls …)`) ; aucune ne visait un fichier protégé |
| « commit d'agent sans aucun passage du filtre » (`hooks.filtre`) | 13 | deux commits dans une commande, ou un script qui commite puis révoque : le filtre avait bien tiré, une fois pour les deux |
| « écriture d'un fichier protégé, cité par `python3 <<` » | 9 | un texte ou une lecture qui nomme le chemin, sans y écrire |
| « fusion par `gh api` refusée : le champ `sha` est le commit de tête du projet » | 8 | le `sha` donné était la tête de la pull request, CI verte ; l'arbre local avait un commit d'avance, le travail suivant |

**Attendu** : ne rien refuser quand une variable se lit dans la commande même (une affectation, une liste de `for`) et mène hors du projet ;
quand elle vient d'une substitution, le refus peut rester, le message donnant d'emblée la forme qui passe, le chemin écrit en entier ;
admettre plusieurs commits dans une commande que le filtre a vue ; comparer le `sha` d'une fusion à la tête de la branche distante, pas à `HEAD`.

**Ce qui prend de vraies fautes, à garder** : l'ajout seul du journal (3 sur 3), la fin de tour sur le poids du contexte (24 passations sur 31).
`memoire.lectures` et `memoire.budgets`, 19 refus, une vraie prise : le reste ajoute une empreinte ou raccourcit un texte.

Vu avec le socle 0.5.0.

## Satisfait quand

- [x] l'humain a envoyé l'issue
