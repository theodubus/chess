<!-- socle: couche=demandes zone=publique -->
# D-0121 — Changer deux tests du moteur pour qu'il choisisse ses coups tranquilles sans les trier

> date : 2026-12-25

## Décision demandée

Autorises-tu à changer deux tests du moteur, l'un parce qu'une de ses affirmations n'est plus vraie, l'autre parce qu'il compte une réserve de mémoire dans une unité qui change ?

## Contexte

**Le projet.** ShallowRed est ton moteur d'échecs, écrit en Rust, dont le but est de jouer le plus fort possible à toutes les cadences classiques.

**Le chantier.** Depuis le 25 déc., où tu as mis la vitesse du moteur au premier rang avec deux autres chantiers, l'ordre dans lequel il essaie ses coups est rendu plus rapide. Une première partie est entrée, plus de 4 % de temps en moins. La suivante est écrite : le moteur ne trie plus ses coups tranquilles, ceux qui ne prennent rien, il cherche le meilleur restant quand il en a besoin. Elle gagne encore environ 4 % de temps, soit +5 Elo attendus, et n'a pas encore joué son match.

**La question.** Deux tests existants tombent avec elle. La règle du projet te réserve tout changement d'une valeur attendue ou affaiblissement d'un test, et le match ne part qu'après ta réponse.

**Premier test, `lelagage_par_compte_rend_le_score_dependant_du_pari`.** Le moteur commence chaque passe de réflexion par un pari sur le score qu'il va trouver ; le test compte combien de fois le score final change avec ce pari. Il fait trois affirmations :

1. avec l'élagage par compte, qui abandonne les derniers coups d'une liste, le score dépend parfois du pari ;
2. sans cet élagage, il en dépend parfois aussi ;
3. l'élagage **augmente** cette dépendance. C'est la seule à retirer : elle n'est plus vraie, avec ou sans le changement.

Relevé en exécutant le test tel quel, puis sur un échantillon trente-deux fois plus grand :

| moteur | tirages | sans l'élagage | avec l'élagage |
|---|---|---|---|
| 21 sept., quand le test a été écrit | 48 | 8 | 15 |
| `main` aujourd'hui, le test tel quel | 48 | 38 | 40 |
| `main` aujourd'hui, en plus grand | 1 536 | 1 088 | 1 095 |
| avec le changement, le test tel quel | 48 | 41 | 36 |
| avec le changement, en plus grand | 1 536 | 1 106 | 1 086 |

En septembre, l'élagage doublait presque la dépendance. Aujourd'hui elle est de sept tirages sur dix dans les deux cas : la troisième affirmation tient ou tombe au hasard de seize positions.

**Second test, `une_ardoise_perdue_se_reconstruit`.** Le moteur garde une réserve de mémoire où chaque niveau de réflexion écrit ses coups ; le test la vide et vérifie qu'elle revient à sa taille. Cette taille se compte aujourd'hui en coups, `MAX_PLY * MAX_MOVES`, 128 niveaux fois 256 coups. Le changement range la réserve par niveau, et la même taille s'écrit `MAX_PLY`, 128 niveaux de 256 coups. Rien n'est affaibli, seule l'unité change. J'ai essayé de garder l'ancienne : le gain de temps disparaît.

## Éléments cités

- T-0175@24933559 — la tâche qui choisit le coup tranquille suivant sans trier la liste, et qui attend cette réponse.
- T-0152@a2d5f904 — la tâche des formes de recherche en file, dont une fait tomber le premier test aussi.

## Où regarder

- Le premier test : [engine/src/search.rs, lignes 6917 à 6931](https://github.com/theodubus/chess/blob/1612ab0a9f7c4e6ceeff9581967cc964a8a4480b/engine/src/search.rs#L6917-L6931). À vérifier, si tu veux : `avec_lmp > sans_lmp` est la seule affirmation à partir.
- Le second : [engine/src/search.rs, ligne 5251](https://github.com/theodubus/chess/blob/1612ab0a9f7c4e6ceeff9581967cc964a8a4480b/engine/src/search.rs#L5251). À vérifier : seul le nombre attendu change, de `MAX_PLY * MAX_MOVES` à `MAX_PLY`.

## Options

- **Autoriser** : la comparaison part du premier test, dont le commentaire dira la mesure d'aujourd'hui ; le nombre du second change avec le code. Effort : quelques minutes de l'agent, puis le match. Risque : aucun que je voie, ni l'un ni l'autre ne gardant une règle du jeu. Réversible : quelques lignes à remettre.
- **Refuser** : le moteur garde son tri et renonce à ~4 % de temps, et un changement de recherche garde une chance sur deux environ de faire tomber le premier test sans raison. Aucun effort. Réversible.

## Conséquences

- **Si tu valides** : le match part dans la file, et le changement entre s'il le gagne.
- **Si tu refuses** : le code reste archivé avec sa mesure, et la tâche se ferme.
- **Sans réponse** : le match attend, et les autres continuent ; les machines ne s'arrêtent pas.

## Recommandation

Valider.

- **Vérifié** : les nombres du tableau ; le gain de temps, dans le conteneur, sur les deux versions livrées du moteur ; aucun autre test du moteur ne tombe, hors les nombres de nœuds, dont tu as déjà autorisé la recopie le 21 déc.
- **Supposé** : le gain en Elo, que seul le match dira.

## Réponses possibles

- `valider` — la comparaison `avec_lmp > sans_lmp` quitte `lelagage_par_compte_rend_le_score_dependant_du_pari`, et la taille attendue par `une_ardoise_perdue_se_reconstruit` devient `MAX_PLY`.
- `refuser` — les deux tests restent tels quels, le changement s'archive.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
