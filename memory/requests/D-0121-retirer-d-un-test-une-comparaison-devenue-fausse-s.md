<!-- socle: couche=demandes zone=publique -->
# D-0121 — Retirer d'un test une comparaison devenue fausse sur main, qui bloque des candidats sans rien garder

> date : 2026-12-25

## Décision demandée

Autorises-tu à retirer une seule comparaison d'un test du moteur, parce que ce qu'elle affirme n'est plus vrai du moteur d'aujourd'hui ?

## Contexte

**Le projet.** ShallowRed est ton moteur d'échecs, écrit en Rust, dont le but est de jouer le plus fort possible à toutes les cadences classiques.

**Le chantier.** Depuis le 25 déc., où tu as mis la vitesse du moteur au premier rang avec deux autres chantiers, l'ordre dans lequel il essaie ses coups est rendu plus rapide. Une première partie est entrée, plus de 4 % de temps en moins. La suivante est écrite : elle ne trie plus les coups tranquilles, ceux qui ne prennent rien, et gagne encore environ 4 % ; son match part dans la file.

**La question.** Cette deuxième partie fait échouer un test, et la cause est le test. Il affirme un fait général sur la recherche, compté sur seize positions seulement, et ce fait n'est plus vrai, avec ou sans le changement. La règle du projet te réserve tout affaiblissement d'un test.

Le test est `lelagage_par_compte_rend_le_score_dependant_du_pari`. Le moteur commence chaque passe de réflexion par un pari sur le score qu'il va trouver ; le test compte combien de fois le score final change avec ce pari. Il fait trois affirmations :

1. avec l'élagage par compte, qui abandonne les derniers coups d'une liste, le score dépend parfois du pari ;
2. sans cet élagage, il en dépend parfois aussi ;
3. l'élagage **augmente** cette dépendance. C'est la seule à retirer.

Relevé en exécutant le test sur le moteur d'aujourd'hui, puis sur un échantillon trente-deux fois plus grand :

| moteur | tirages | sans l'élagage | avec l'élagage |
|---|---|---|---|
| 21 sept., quand le test a été écrit | 48 | 8 | 15 |
| `main` aujourd'hui, le test tel quel | 48 | 38 | 40 |
| `main` aujourd'hui, en plus grand | 1 536 | 1 088 | 1 095 |
| avec le changement, le test tel quel | 48 | 41 | 36 |
| avec le changement, en plus grand | 1 536 | 1 106 | 1 086 |

En septembre, l'élagage doublait presque la dépendance. Aujourd'hui elle est de sept tirages sur dix dans les deux cas : le reste de la recherche l'a rattrapé, et la troisième affirmation tient ou tombe au hasard de seize positions.

## Éléments cités

- T-0175@060c2c1c — la tâche qui choisit le coup tranquille suivant sans trier la liste, et que ce test arrête.
- T-0152@a2d5f904 — la tâche des formes de recherche en file, dont une fait tomber le même test.

## Où regarder

- Le test d'aujourd'hui : [engine/src/search.rs, lignes 6917 à 6931](https://github.com/theodubus/chess/blob/1612ab0a9f7c4e6ceeff9581967cc964a8a4480b/engine/src/search.rs#L6917-L6931). À vérifier, si tu veux : la troisième affirmation, `avec_lmp > sans_lmp`, est la seule à partir.

## Options

- **Retirer la comparaison** : les deux autres affirmations restent, et le commentaire du test dit la mesure d'aujourd'hui. Effort : quelques minutes de l'agent. Risque : aucun que je voie, le test ne gardant aucune règle du jeu ni aucun invariant. Réversible : quelques lignes à remettre.
- **Garder le test tel quel** : un changement de recherche a une chance sur deux environ de le faire tomber sans raison. Aucun effort. Risque : de bons changements arrêtés ou retardés. Réversible.

## Conséquences

- **Si tu valides** : la comparaison part, dans un commit à part, et le changement peut entrer si son match est gagné.
- **Si tu refuses** : le test reste ; le match se joue quand même, et un gain attendrait une autre solution.
- **Sans réponse** : le match se joue, et rien d'autre n'attend avant son verdict, dans un à deux jours.

## Recommandation

Valider.

- **Vérifié** : les nombres du tableau ; le changement ne fait tomber aucun autre test du moteur, hors les nombres de nœuds qu'il change par construction.
- **Supposé** : la « chance sur deux », déduite des deux taux égaux.

## Réponses possibles

- `valider` — la comparaison `avec_lmp > sans_lmp` quitte `lelagage_par_compte_rend_le_score_dependant_du_pari`, le reste du test demeure.
- `refuser` — le test reste tel quel.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
