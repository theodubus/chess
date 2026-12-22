<!-- socle: couche=demandes zone=publique -->
# D-0097 — Comment faire entrer #423, que le contrôle tests.regression du socle refuse à tort pour le correctif du pat (23e334b) ?

> date : 2026-12-21 · retirée : sans objet, la mise à jour du socle a corrigé le faux refus, et Théo a confié la fusion à l'agent en approuvant ses fichiers protégés

## Décision demandée

Fusionner toi-même #423 en levant un instant la règle qui protège `main`, le seul contrôle rouge étant un faux refus du socle démontré ici, ou attendre une mise à jour du socle qui corrige ce contrôle.

## Contexte

**Le projet.** chess, alias ShallowRed, est ton moteur d'échecs en Rust qui parle UCI, avec son interface ; l'agent cherche le meilleur Elo possible, et chaque changement se mesure par un match entre deux versions sur les runners de GitHub. Le dépôt porte le « socle », ton outillage de mémoire, de hooks et de contrôles, dans `.socle/`.

**Le chantier.** La pull request #423 porte le travail du 21 décembre : le nouveau réseau n10r16h512e, embarqué après avoir gagné +11,5 Elo, et le correctif du pat dans la quiescence (la recherche des captures au bout de l'arbre, qui ne voyait pas qu'un camp sans coup est pat), qui a tenu son critère : −1,1 ± 2,9 Elo sur 11 200 parties, aucune régression démontrée. Le même jour, tu avais validé une branche neuve parce que #422 était bloquée par ce même contrôle.

**La question.** #423 est bloquée à son tour, et le diagnostic d'alors était faux : ce n'est pas notre test qui ne compile pas sur le commit d'avant, c'est le contrôle du socle qui greffe mal.

Le détail. Le contrôle `tests.regression` exige qu'un commit « fix: » apporte un test qui, posé sur le commit d'avant, s'y compile et y échoue. Pour un test écrit dans le module du code, il ne pose sur le commit d'avant que les lignes qu'il croit « de test ». Or il traite toute ligne `#[cfg(test)]` comme l'ouverture d'un module de tests, jusqu'à la fin du premier bloc d'accolades qui suit. Le champ `path_base`, marqué `#[cfg(test)]` dans la structure `Search`, lui fait ainsi prendre tout le bloc `impl Search` (lignes 477 à 2504) pour du test. Il greffe alors l'appel du filtre du pat, dans la quiescence, sans la fonction appelée, définie plus bas : `error[E0425]: cannot find function only_king_moves_quietly`, reproduit à l'identique ici. Greffés correctement, les deux tests compilent sur le commit d'avant et y échouent, comme il le faut.

Tout correctif d'une méthode de `Search` tombera dans le même piège, sur n'importe quelle branche : refaire une branche ne servirait à rien. Le commit ne peut pas être réécrit sans un push forcé, refusé. Ce refus-là n'admet aucune exemption par une demande validée. La règle « Protect main » exige ce contrôle, sans contournement prévu, même pour toi ; tu peux seulement la relâcher le temps d'une fusion, dans les réglages du dépôt. Tout le reste de la CI de #423 est vert : « Moteur », les binaires des quatre systèmes et le même arbre sur chacun.

## Éléments cités

- B-0121@6b3e8b5b — le besoin du correctif du pat, clos sur son verdict.
- 23e334b — le commit « fix: » du correctif, au même code que celui que le match a mesuré.
- J-2026-12-21-AA@cb42d6e9 — l'entrée du journal qui avait mal diagnostiqué le refus de #422.
- D-0094@7520fbf4 — ta décision du 21 décembre qui a remplacé #422 par #423.

## Où regarder

- [#423](https://github.com/theodubus/chess/pull/423) : la CI, le seul contrôle rouge est « Socle — verify, contrôles, auto-test » sur `tests.regression`.
- [Le job en échec](https://github.com/theodubus/chess/actions/runs/50905615281/job/157136931234) : la ligne `tests.regression`.

## Options

- **Fusionner toi-même #423** : dans Settings, Rules, la règle « Protect main », retirer un instant le contrôle exigé du socle (ou t'ajouter en contournement), fusionner #423 par « Create a merge commit », puis rétablir la règle. Effort : quelques minutes ; risque : faible, le faux refus est démontré et le reste est vert ; réversible pour la règle, une fusion ne se défait pas sans révocation.
- **Attendre une mise à jour du socle** qui corrige le contrôle : tu transmets le constat (le prompt du récap), puis l'agent applique la mise à jour sur la branche, et #423 passe. Effort : le tien pour transmettre, une session pour mettre à jour ; risque : nul ; délai : jusqu'à la correction, n10r16h512e restant hors de `main`.

## Conséquences

- Si tu valides : tu fusionnes #423 ; la session suivante repart de `main`, et le constat part quand même au socle.
- Si tu refuses : #423 attend la mise à jour du socle ; les lots suivants s'y ajoutent.
- Sans réponse : comme un refus, #423 attend.

## Recommandation

Fusionner toi-même maintenant. Vérifié : la greffe du contrôle, reproduite, rend l'erreur exacte de la CI, et la greffe correcte compile et échoue sur le commit d'avant ; tout le reste de la CI de #423 est vert. Supposé : qu'aucun autre contrôle ne bloquerait après, la CI n'ayant relevé que celui-là.

## Réponses possibles

- `valider` — tu fusionnes #423 toi-même, la règle relâchée le temps de la fusion.
- `refuser` — #423 attend une mise à jour du socle qui corrige le contrôle.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
