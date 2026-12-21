<!-- socle: couche=demandes zone=publique -->
# D-0094 — Comment faire entrer #422 dans main, que le contrôle de régression du socle bloque pour f9d3d65

> date : 2026-12-21

## Décision demandée

Autoriser l'agent à pousser une branche neuve, sans le correctif du pat et sa révocation, pour y porter le contenu de la pull request #422 qui ne peut plus passer la CI, ou fusionner toi-même #422 par une exemption temporaire de la règle qui protège `main`.

## Contexte

**Le projet.** chess, alias ShallowRed, est un moteur d'échecs en Rust qui parle UCI, avec son interface ; l'agent cherche le meilleur Elo possible, et chaque changement de recherche se mesure par un match entre deux commits sur les runners de GitHub. Le dépôt porte aussi le « socle », ton outillage de mémoire, de hooks et de contrôles, installé dans `.socle/`.

**Le chantier.** Le lot en cours (un groupe de tâches mené et relu ensemble) corrige la quiescence, la recherche des captures au bout de l'arbre, qui ne voit pas le pat d'un camp sans pièce ni coup de pion. Le correctif a été commité ce 21 décembre puis révoqué aussitôt, selon la règle du projet : on mesure un commit révoqué, et s'il gagne, on « révoque la révocation », un commit qui annule l'annulation. Son match tourne jusque vers 22 h 10 à 23 h 05. Depuis le 17 décembre, tu veux que l'agent fusionne lui-même ses pull requests à CI verte.

**La question.** La CI de #422 est rouge, et elle le restera quoi que fasse l'agent sur sa branche : le contrôle du socle qui exige qu'un correctif livre un test échouant sur le commit d'avant refuse le correctif du pat, `f9d3d65`, et il juge tous les commits d'une pull request depuis `main`.

Le détail : un commit intitulé « fix: » doit apporter un test qui, posé sur le commit parent, s'y compile et y échoue. Trois tests accompagnent le correctif ; deux échouent bien sur le parent, mais le troisième appelle une fonction que le correctif crée, le filtre qui décide quand chercher le pat, et ne compile donc pas sur le parent. Le contrôle le refuse alors (« son test ne se charge pas sur le parent ») et n'admet aucune exception, même par une demande validée. C'est le seul contrôle rouge : « Moteur » et les autres sont verts. La CI du push est verte, car elle ne juge que les commits poussés ; celle de la pull request, qui juge toute la plage depuis `main`, est rouge, et la règle « Protect main » du dépôt exige ce contrôle, sans aucune exemption, même pour toi.

Pourquoi `f9d3d65` doit rester atteignable, c'est-à-dire présent dans une branche (un commit qu'aucune branche ne contient peut être effacé par GitHub) : le journal cite ce commit comme celui que le match a mesuré, et `tools/ref.sh f9d3d65` doit pouvoir reconstruire exactement ce binaire pour vérifier ou rejouer le verdict. Le réécrire demanderait un push forcé et le perdrait. Et l'agent n'a le droit de pousser que sur `claude/dreamy-archimedes-2kgddy` : c'est la consigne de sa session cloud, qui en exige ta permission explicite pour toute autre branche ; ta réponse ici la donne, sans réglage à changer.

Le correctif et sa révocation s'annulent : le code de #422 est celui de `main`. Le reste de #422 : des entrées de la mémoire du projet (journal, backlog, décisions), des rustines (des correctifs gardés en fichiers dans `tools/attic/`, l'« attic »), la revue de cap de ce matin (le relecteur qui juge si le travail va vers le but) et ton commit qui lui ajoute deux entrées dans l'adaptateur du socle, approuvé par ta réponse à une demande ce matin.

Le cas peut revenir : un correctif dont un test appelle une fonction neuve. L'agent en tire la règle, pour la suite : le test d'une fonction neuve va dans un commit à part, qui n'est pas un « fix: ».

## Éléments cités

- D-0094 — le numéro de cette demande ; le suffixe `@…` d'un identifiant est l'empreinte de la version lue.
- #422 — la pull request de la branche de travail de l'agent, qui porte depuis ce matin la revue de cap, tes entrées de l'adaptateur et le lot du pat.
- f9d3d65 — le commit du correctif du pat, intitulé « fix: la quiescence voit le pat, aux filtres de Stockfish 19 », celui que le match mesure.
- 0906b50 — le commit qui révoque `f9d3d65` le temps de son match.
- 2527a8f — le dernier commit de #422 avant le correctif, qui contient déjà tout #422 d'avant, ton commit compris, sous ses identifiants actuels.
- T-0092@27566b52 — la tâche du correctif du pat : ses tests, sa sonde (le binaire de mesure qui compte les pats), son match.
- B-0121@b3025bdf — le besoin : corriger le pat manqué par la quiescence, aux conditions que Stockfish 19 met à sa recherche.
- C-0023@b70c9d61 — ta consigne du 17 décembre : une session qui reprend le travail d'une session précédente fusionne elle-même la pull request en cours.

## Où regarder

- [#422](https://github.com/theodubus/chess/pull/422) : la pull request, et sa CI rouge.
- [le job en échec](https://github.com/theodubus/chess/actions/runs/50845267608/job/156927729089) : la ligne `tests.regression ECHEC`, qui nomme `f9d3d65`.
- [le contrôle](https://github.com/theodubus/chess/blob/7c0996816685a72ff5bb83e7b386d1211299d700/.socle/engine/socle/checks_tests.py#L894-L903) : le refus d'un test qui ne compile pas sur le parent, sans exception possible.
- [les règles du dépôt](https://github.com/theodubus/chess/settings/rules) : « Protect main », ses contrôles exigés et sa liste d'exemptions, vide.

## Options

- **`branche-neuve`** : l'agent crée `claude/dreamy-archimedes-2kgddy-2` à partir de `2527a8f`, tel quel, puis y reprend un à un les commits de #422 venus après la révocation, sans `f9d3d65` ni `0906b50`. Il vérifie que le contenu final est exactement celui de #422 ; au moindre conflit ou écart, il s'arrête sans rien pousser et te le dit. Sinon il pousse, ouvre la pull request, ferme #422 sans supprimer sa branche, et continue sur la neuve. L'ancienne branche reste, et avec elle `f9d3d65` ; la garder pour toujours ne coûte rien, la supprimer un jour perdrait `f9d3d65`, dont le contenu resterait dans `tools/attic/b0121-pat-quiescence.patch`. Si le correctif gagne, il rentre par un nouveau commit au même code, avec les deux tests qui échouent sur le parent ; le test du filtre suit dans un commit à part. Effort pour toi : aucun. Réversible : oui, rien n'est supprimé.
- **`exemption`** : dans les règles du dépôt, tu ajoutes « Repository admin » à la liste d'exemptions de « Protect main » ; tu fusionnes #422 par « Create a merge commit », en cochant l'option de passer outre que GitHub affiche alors sous le bouton ; puis tu retires l'exemption. Tu peux le faire quand tu veux, avant ou après le verdict : les matchs ont déjà construit leurs binaires. `f9d3d65` entre dans `main` pour toujours. Si le correctif gagne, la révocation de la révocation est un commit « Revert », pas un « fix: » : le contrôle ne le juge pas. Effort : cinq minutes dans les réglages. Risque : une exemption oubliée affaiblit la protection de `main`. Réversible : oui. En attendant ta fusion, l'agent continue sur la branche.

## Conséquences

Si tu valides, l'agent construit la branche neuve dans le tour, et la pousse si son contenu est celui de #422 ; ses pull requests suivantes fusionnent à CI verte comme d'habitude. Avec `exemption`, l'agent continue sur la branche, et repart de `main` après ta fusion. Si tu refuses, #422 reste rouge, et tout le travail suivant s'y empile sans pouvoir entrer dans `main`, jusqu'à ce que tu choisisses l'une des deux voies. Sans réponse, de même ; rien ne se perd.

## Recommandation

`branche-neuve`, qui ne te demande rien. Vérifié : le job rouge nomme `f9d3d65`, seul contrôle rouge ; le contrôle juge toute la plage depuis `main` et n'admet aucune exception pour un test qui ne compile pas sur le parent ; « Protect main » exige ce contrôle et n'a aucune exemption ; la CI du push sur le même commit est verte ; le code de #422 est celui de `main`. Supposé : les commits d'après la révocation se reprennent sans conflit, puisqu'elle a rendu le code d'avant. Si tu tiens à ce que `f9d3d65` soit dans `main` pour toujours, `exemption` le fait.

## Réponses possibles

- `valider` — `branche-neuve` : l'agent construit `claude/dreamy-archimedes-2kgddy-2`, la pousse si son contenu est celui de #422, et y continue ; l'ancienne branche reste.
- `exemption` — tu fusionnes #422 toi-même par une exemption temporaire ; l'agent continue sur sa branche en attendant.
- `refuser` — #422 reste ouverte et rouge ; l'agent continue dessus.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
