<!-- socle: couche=demandes zone=publique -->
# D-0088 — Autoriser les deux candidats de B-0124 à recopier les nombres de nœuds du banc dans les tests qui figent l'arbre

> date : 2026-12-19

## Décision demandée

Autoriser les deux candidats de B-0124 à changer une seule valeur attendue : le nombre de nœuds du test `larbre_de_recherche_ne_bouge_pas_en_silence`, mis à celui que chaque candidat mesure. Le commit candidat le change, et sa révocation le remet ; un candidat gagnant le garde.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust, qui parle UCI, le protocole standard entre moteurs et interfaces. Tu le développes pour qu'il soit le plus fort possible à toutes les cadences classiques, et l'agent mesure chaque changement avant de le faire entrer.

**Le chantier.** Le 15 décembre, tu as fixé l'ordre du jalon qui rejuge les techniques d'autres moteurs. Tu as demandé aussi que cette demande-ci soit posée tôt, sans attendre son rang. B-0124 mesure deux changements de la table de transposition, la mémoire où la recherche range ce qu'elle a déjà calculé. Le premier remplace une entrée de la même position moins profonde de quatre plis au plus, comme Obsidian et Berserk. Le second mêle à la clé de la table le compteur des cinquante coups, comme Reckless. Chacun se mesure par un match à `8+0,08`.

**La question.** Chaque candidat change l'arbre de recherche, donc le nombre de nœuds du banc. Un test fige ce nombre, et changer une valeur attendue demande ton accord : sans lui, aucun candidat ne peut même être commité pour son match. Les deux entrées des θ de SPSA ont demandé la même chose, les 3 et 12 décembre.

Le **banc** cherche six positions fixes à profondeur fixe, avec l'évaluation faite main, qui ne joue plus mais rend le compte déterministe. Son nombre de nœuds sert d'empreinte de l'arbre. Un **candidat** est un commit révoqué aussitôt : le match le compare à la référence, puis la révocation remet le code d'avant, jusqu'au verdict.

**Éprouvé** dans une copie jetable, le 19 décembre, sur la règle d'Obsidian sans son terme de variante principale : toute la suite du moteur ne fait tomber que deux tests, et la règle seule.
1. `larbre_de_recherche_ne_bouge_pas_en_silence` : 41 380 → 41 527 nœuds à la profondeur 6. C'est la valeur que cette demande autorise.
2. `larbre_de_la_profondeur_7_est_celui_qu_annonce_la_doc` lit la référence dans `README.md` et `AGENTS.md` : on corrige la documentation, pas le test, ce qui ne demande pas d'accord.

Aucun test de la table ne tombe. Avec le terme de variante principale d'Obsidian, la marge passe de quatre à six plis sur un nœud de la variante principale. Simulé sur toutes les écritures, il fait tomber `une_entree_profonde_nest_pas_ecrasee_par_une_superficielle`, qui écrit une profondeur 8 puis 2. Passé par un argument, ce test l'appelle hors de la variante principale et passe tel quel : il n'est pas dans cette demande. **Non éprouvé** : la clé mêlée aux cinquante coups, pas encore écrite. Si elle fait tomber un autre test, une demande neuve le nommera.

## Éléments cités

- B-0124@f6528aff — le besoin : mesurer les deux changements de la table, chacun par son match.
- D-0080@1795bd89 — ta décision du 15 déc. sur l'ordre du jalon, qui demande de poser cette demande tôt.
- D-0057@8685aaa2 — la demande validée du 3 déc. pour le premier θ de SPSA, qui changeait déjà ce nombre de nœuds.
- D-0070@b6c75fc5 — la demande validée du 12 déc. pour le second θ, de même : 41 521 → 41 380.
- J-2026-12-19-O@e24c5f08 — l'entrée du journal où cette vérification a été annoncée.

## Où regarder

- [engine/tests/bench_reference.rs](https://github.com/theodubus/chess/blob/53d38b323685dec388c88f882243d281abef1a20/engine/tests/bench_reference.rs) : vérifier que `larbre_de_recherche_ne_bouge_pas_en_silence` ne fait que comparer `NOEUDS` au banc, et dit de le recopier sur un changement délibéré.
- [B-0124](https://github.com/theodubus/chess/blob/53d38b323685dec388c88f882243d281abef1a20/memory/backlog/B-0124-mesurer-deux-changements-de-la-table-le-remplaceme.md) : les deux techniques, leurs mesures chez les autres moteurs et l'attendu.

## Options

- **Valider** : chaque candidat porte son propre nombre de nœuds, sa révocation remet 41 380 (ou le nombre en vigueur), et un gagnant garde le sien. Effort nul pour toi ; risque faible, le banc reste confronté à la documentation ; réversible commit par commit.
- **Refuser** : B-0124 ne se mesure pas, ses deux techniques restent hors du moteur. Rien ne change ; réversible par une demande neuve.

## Conséquences

- **Si tu valides** : les candidats de B-0124 s'écrivent et partent en match à leur rang dans le jalon, sans t'attendre ; la valeur ne change que dans leurs commits, et seulement pour ce test.
- **Si tu refuses** : B-0124 se ferme sans mesure, et le jalon passe au besoin suivant.
- **Sans réponse** : B-0124 attend ; le jalon avance sur les autres besoins.

## Recommandation

Valider. **Vérifié** : sous la règle de remplacement, la suite ne fait tomber que ces deux tests, dont un seul porte une valeur à changer ; les deux θ ont suivi le même chemin. **Supposé** : la clé mêlée aux cinquante coups ne change pas d'autre valeur attendue. Quelques tests de `engine/src/search.rs` sondent la table par la clé de la position : ils devront peut-être la calculer comme le candidat, ce qui change leur code, pas ce qu'ils attendent.

## Réponses possibles

- `valider` — les deux candidats de B-0124 peuvent changer `NOEUDS` dans `larbre_de_recherche_ne_bouge_pas_en_silence`, à leur propre compte, le temps de leur match, et un gagnant le garde.
- `refuser` — B-0124 se ferme sans mesure.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
