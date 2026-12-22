<!-- socle: couche=demandes zone=publique -->
# D-0101 — Laisser les grandes pages renommer trois champs lus par six tests, sans changer aucune valeur attendue

> date : 2026-12-22

## Décision demandée

Autoriser le changement des grandes pages à récrire, dans six tests de la recherche, le nom de trois champs que leurs assertions lisent ; aucune valeur attendue ne change.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust, qui parle UCI ; l'agent cherche le meilleur Elo possible et mesure chaque changement avant de le faire entrer dans `main`.

**Le chantier.** Les grandes pages : le moteur demande au noyau Linux des pages de mémoire de 2 Mo au lieu de 4 Ko pour les tables qu'il lit au hasard. Mesuré aujourd'hui, il cherche exactement le même arbre en 6 % de temps en moins ; par conversion, et non par un match, cela vaudrait +7 à +10 Elo. Le code est écrit ; restent sa relecture et le balayage de mutation, puis son entrée dans `main`, une fois lancé le match qui conclut la campagne de réglage en cours.

**La question.** Pour tenir dans deux grandes pages, les six historiques d'un fil (ce que la recherche retient des coups qui ont bien ou mal marché) passent de six tableaux séparés à un seul bloc, `histories`. Les tests qui les lisent doivent donc écrire leur nouveau chemin, et le garde-fou qui protège les tests refuse toute assertion récrite sans ton accord, même quand sa valeur ne bouge pas.

Le détail : trois noms changent, partout de la même façon.

| avant | après |
|---|---|
| `s.history` | `s.histories.butterfly` |
| `s.continuation` | `s.histories.continuation` |
| `s.continuation_correction` | `s.histories.continuation_correction` |

Les six tests, tous dans `engine/src/search.rs` :

- `une_coupure_tranquille_nourrit_la_continuation_de_ses_deux_contextes`
- `le_malus_punit_les_tranquilles_essayes_et_reste_borne`
- `une_recherche_punit_des_tranquilles`
- `la_gravite_borne_chaque_note_sans_toucher_aux_autres`
- `la_continuation_survit_a_go_et_se_vide_a_ucinewgame`
- `la_continuation_de_la_correction_range_chaque_paire_dans_sa_table`

## Éléments cités

- T-0102@712c7d83 — la tâche qui mesure les grandes pages, puis les fait entrer si le gain est démontré.
- J-2026-12-22-AF@41d693b7 — la mesure du 22 décembre à 13 h 34 : × 0,940 du temps de `main`, au même arbre, la règle écrite avant tenue.

## Où regarder

- [La rustine du changement](https://github.com/theodubus/chess/blob/6935fe98204490aa7f13c822350a2556c73da419/tools/attic/b0147-candidat.patch) : ses blocs d'`engine/src/search.rs` après `mod tests` ne changent que ces noms, et les retours à la ligne qui en découlent.

## Options

- **`valider`** : les six tests suivent le renommage dans le commit du changement. Effort nul pour toi ; risque faible, l'arbre de recherche étant le même au nœud près ; réversible en annulant ce commit.
- **`refuser`** : l'agent garde les six tableaux séparés, sous leurs noms actuels, et cherche à obtenir de grandes pages autrement. Effort pour l'agent : une autre forme à écrire et une mesure neuve ; risque : un gain moindre ; réversible, rien n'étant entré.

## Conséquences

Si tu valides, le changement entre dans `main` dès que sa relecture est finie et que le match des réglages est lancé, sans autre question. Si tu refuses, il reste à l'attic et l'agent en écrit une autre forme. Sans réponse, il attend, et l'agent continue le reste.

## Recommandation

`valider`. Vérifié : en remettant les anciens noms dans le fichier nouveau, puis en passant le formateur, le module de tests entier redevient identique à celui de `main`, à un commentaire près (la mémoire que coûteraient mille fils). Supposé : le gain en Elo, déduit du temps et jamais joué.

## Réponses possibles

- `valider` — ces six tests peuvent suivre le renommage des trois champs, sans qu'aucune valeur attendue change.
- `refuser` — les grandes pages restent à l'attic sous cette forme, et l'agent en cherche une qui garde les champs séparés.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
