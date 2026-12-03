<!-- socle: couche=demandes zone=publique -->
# D-0057 — Autoriser les changements de tests qu'entraîne l'entrée du θ SPSA dans les défauts du moteur

> date : 2026-12-03

## Décision demandée

Autoriser les changements de huit tests, listés plus bas avec chaque valeur avant et après, pour que les treize réglages trouvés par la campagne SPSA, qui gagnent +10 Elo, deviennent les valeurs par défaut du moteur.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust, qui parle le protocole UCI, avec son interface ; tu le développes pour le rendre aussi fort que possible à toutes les cadences, et l'agent en mène les changements et les mesures.

**Le chantier.** Régler ensemble treize marges et constantes de la recherche par SPSA, une méthode qui fait jouer des paires de moteurs légèrement perturbés et suit le gradient du score. Tu as validé le 12 nov. de la jouer sur le réseau qui joue. La campagne a tourné le 2 déc. (32 000 parties, 60 heures de runners GitHub) ; son résultat, les treize valeurs finales arrondies (le « θ »), vient d'être mesuré contre le moteur actuel : **+10,15 ± 1,75 Elo (intervalle à 95 %) sur 33 600 parties à 8 s + 0,08 s par coup, en douze jobs de runner qui s'accordent entre eux, gain démontré** au critère écrit avant le match : la borne basse de l'intervalle au-dessus de zéro, et aucun job dont la borne haute soit sous zéro. Le 2 déc., l'agent avait décidé de mesurer le θ sans toucher aux tests (le candidat compilé avec ses valeurs passées en variables de compilation, le reste du code identique), et de ne te demander de changer les tests qu'en cas de gain.

**La question.** Écrire le θ dans les défauts du moteur fait tomber huit tests : six recopient des valeurs calculées sur les anciens défauts, deux assertent une propriété que le θ déplace. La politique du projet interdit à l'agent de changer une valeur attendue sans ton accord, et le θ n'entre pas tant que tu n'as pas répondu.

Les treize valeurs, de l'ancien défaut au θ : marge de la futilité inverse 100 → 99 ; futilité aux nœuds frontières 140 → 135, et 20 → 19 par pli ; élagage par l'échange statique (SEE, ce qu'une capture perd en matériel au bout des échanges) 100 → 94 par pli ; marge singulière 10 → 5 par pli ; fenêtre d'aspiration 25 → 18 ; élagage delta 200 → 199 ; réductions des coups tardifs (LMR) 75 → 76 et 225 → 232 ; élagage par compte de coups 6 → 5 ; diviseur de l'historique dans la LMR 6 000 → 5 960 ; poids de l'historique de correction 100 → 88 ; bonus d'historique 100 → 103 %.

Deux mots du projet : le **banc** cherche six positions fixes à profondeur fixe, et son nombre de nœuds sert d'empreinte de l'arbre de recherche ; l'évaluation **faite main**, écrite à la main, ne joue plus, le **réseau** de neurones joue, mais elle reste celle du banc et des tests de recherche.

L'adoption a été éprouvée dans une copie jetable, rien de commité : avec les changements ci-dessous, `tools/verify.sh`, la vérification complète du dépôt, y passe en entier. Les six recopies, chaque valeur relevée en exécutant le code :

1. `sans_variable_les_reglages_valent_leur_defaut` (`engine/src/search.rs`) : sa liste des défauts passe aux dix valeurs du θ qu'elle porte ; les trois autres, ajoutées plus tard, n'y figurent pas.
2. `la_marge_de_futilite_croit_avec_la_profondeur` : 160 → 154 à la profondeur 1, 260 → 249 à la 6.
3. `le_bonus_d_historique_suit_la_profondeur_et_se_borne` : 125 → 129, 461 → 475, 1 469 → 1 513, le plafond 1 561 → 1 607 (le code calcule en entiers, tronqués : 1 561 × 103 / 100 = 1 607).
4. `les_marges_suivent_l_echelle_de_l_evaluation_qui_joue` : la fenêtre d'aspiration 25 → 18 à l'évaluation faite main, 71 → 51 au réseau.
5. `larbre_de_recherche_ne_bouge_pas_en_silence` (`engine/tests/bench_reference.rs`) : 38 481 → 41 521 nœuds au banc à la profondeur 6 ; la référence de la profondeur 7 passe de 77 429 à 85 436 dans `README.md` et `AGENTS.md`.
6. `chaque_parametre_d_un_etat_est_un_reglage_du_moteur` (`tools/src/bin/spsa.rs`, le pilote de SPSA) : 6 000 → 5 960, 100 → 88, 6 → 5, et ses trois témoins (des états faux exprès, que le test doit refuser) recalés de 6 à 5 ; l'état de départ des campagnes, `tools/spsa/n19.txt`, que ce test exige égal aux défauts, passe au θ.

Les deux reformulations :

7. `une_capture_perdante_se_saute_selon_la_profondeur` : ses deux positions se recalent (la dame qui perd 880 s'élague jusqu'à la profondeur 9 au lieu de 8, la tour qui perd 400 jusqu'à la 4 au lieu de 3). Mais son cas de la borne exacte, « une perte égale à la marge se cherche », reposait sur 400 = 4 × 100 ; à 94, aucune perte que l'échange statique peut rendre n'est un multiple de la marge. La comparaison s'extrait en une petite fonction, la même expression (l'arbre ne bouge pas d'un nœud), et sa borne se teste à chaque profondeur, quelle que soit la marge.
8. `les_extensions_singulieres_allongent_l_arbre` : il asserte qu'à la profondeur 9 du banc les extensions singulières allongent l'arbre ; sous le θ, elles le raccourcissent (0,959). Une règle écrite le 3 nov., avant tout verdict, prévoit ce cas : passer à la profondeur 11 s'il y tient. À la 11, avec contre sans vaut 1,152 sur les anciens défauts et 1,417 sous le θ. Il passe à la 11, ce qui porte sa durée en debug de 6 à 17 secondes ; son voisin sur l'extension négative reste à la 9, où il tient. Ce qu'il garde : que les extensions singulières, une fois branchées, changent l'arbre dans le sens prévu sur un vrai banc, ce qu'un code débranché par erreur ne ferait pas ; la règle de l'extension elle-même est gardée par d'autres tests, sur des positions construites pour elle, qui passent sous le θ.

## Éléments cités

- J-2026-12-03-B@0c97f633 — l'entrée du journal qui relève le match du θ : les douze jobs, le critère, la copie jetable et chaque test qui y tombe.
- ADR-0043@e50b8ec5 — la décision du 2 déc. de mesurer le θ par les seuls réglages du candidat, et de poser cette demande s'il gagnait.
- J-2026-11-18-EF@84fce727 — la règle écrite le 3 nov. pour le test des extensions singulières, la profondeur 11 s'il y tient, archivée au journal le 18 nov., d'où sa date.
- B-0017@d4c4e38a — le besoin de la campagne SPSA, qui porte désormais sa règle de reprise à chaque réseau.

## Où regarder

- [Le verdict du θ, J-2026-12-03-B](https://github.com/theodubus/chess/blob/1769876dc4667f3ccd1fc629a4253045798e5033/memory/journal/2026-12-3.md#j-2026-12-03-b--le-verdict-du-%CE%B8-spsa-contre-main--1015--175-%C3%A0-8008-sur-33-600-parties-homog%C3%A8ne--gain-d%C3%A9montr%C3%A9-la-demande-sur-les-tests-pos%C3%A9e-avant-son-entr%C3%A9e) — vérifier le tableau des douze jobs, le critère, les deux reformulations et leurs mesures.
- [La décision du 2 déc., ADR-0043](https://github.com/theodubus/chess/blob/1769876dc4667f3ccd1fc629a4253045798e5033/memory/decisions/ADR-0043-le-d-une-campagne-spsa-se-mesure-par-les-reglages.md) — ce que la décision du 2 déc. prévoyait au gain.
- [La règle du 3 nov., J-2026-11-18-EF](https://github.com/theodubus/chess/blob/1769876dc4667f3ccd1fc629a4253045798e5033/memory/journal/2026-11-35.md#j-2026-11-18-ef--archive-de-toolsreadmemd--n-23--le-test-des-extensions-singuli%C3%A8res--mesur%C3%A9-sur-main-le-3-nov-traitement-%C3%A9crit-avant-le-verdict-de-c59) — la règle du 3 nov. pour le test des extensions singulières.

## Options

- **Valider** : le θ entre en un commit, avec ces huit tests, la référence du banc, et la table des rustines (des changements mesurés et rejetés, gardés en fichiers de correctif pour être rejoués) : quatre cessent de s'appliquer telles quelles, une parce que son changement, la marge singulière à 5, entre avec le θ, trois parce qu'elles touchent la ligne de la référence du banc ; rien ne s'en perd, elles se rafraîchissent le jour où on les rejoue. Puis la vérification complète et une pull request fusionnée à CI verte. Effort : un lot court. Risque : faible, l'arbre est celui du candidat qui a gagné, au nœud près (85 436 nœuds au banc) ; le θ seul donnait le même binaire à l'octet près (vérifié le 2 déc.), la fonction extraite au test 7 pouvant changer le code machine sans changer un nœud. Réversible : un commit à révoquer. Valider couvre les huit ensemble : pour en écarter un, répondre `refuser` en le nommant, et la demande se repose sans lui.
- **Refuser** : les défauts restent ; le +10 mesuré est perdu, et le verdict s'inscrit dans le fait de la mémoire qui tient chaque réglage et les mesures qui le bornent. Effort nul. Réversible : la demande peut se reposer sur un fait nouveau.

## Conséquences

- Si tu valides : l'adoption se fait dans la foulée, puis un balayage de mutation (le contrôle qui modifie le code au hasard pour vérifier que les tests le voient), l'arbre ayant changé. Aucun match à cadence plus longue ne le précède : 8 s + 0,08 s est la cadence du réglage et la plus longue où un effet de cette taille se tranche en une demi-journée de runners ; plus longue, il en faudrait plusieurs fois plus. Valider n'engage à rien d'autre ; si une mesure à cadence longue, un jour, le trouvait perdant, il se jugerait et se révoquerait comme tout changement.
- Si tu refuses : rien ne change dans le moteur ; la prochaine campagne repart des anciens défauts.
- Sans réponse : le θ attend, le moteur joue sans lui ; l'agent avance sur d'autres tâches.

## Recommandation

Valider. **Vérifié** : le gain, +10,15 ± 1,75, borne basse +8,40, aucun job contraire, groupe homogène (p = 0,20) ; la vérification complète de la copie jetable avec ces changements ; les mesures avec contre sans des extensions singulières aux profondeurs 9 à 11, sur les deux jeux de défauts ; la recherche des pertes multiples de 94. **Supposé** : que le θ garde son avance à cadence plus longue, la cible du projet ; ce match ne l'a mesuré qu'à 8 s + 0,08 s.

## Réponses possibles

- `valider` — le θ entre dans les défauts, avec les huit tests changés comme décrit.
- `refuser` — les défauts restent, le verdict s'inscrit comme une borne.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
