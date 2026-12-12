<!-- socle: couche=demandes zone=publique -->
# D-0070 — Autoriser les changements de tests qu'entraîne l'entrée du θ de la deuxième campagne SPSA, B-0100 compris

> date : 2026-12-12

## Décision demandée

Autoriser, pour que les treize réglages de la deuxième campagne SPSA (+2,1 Elo) deviennent les défauts du moteur, sept tests changés dans leur code, la référence du banc changée dans la documentation que lisent deux autres, et un test ajouté : chacun nommé plus bas, sa valeur avant et après.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust, qui parle UCI, le protocole standard entre moteurs et interfaces ; tu le développes pour le rendre aussi fort que possible à toutes les cadences, et l'agent en mène les changements et les mesures.

**Le chantier.** Régler ensemble treize constantes de la recherche à chaque nouveau réseau de neurones (celui qui évalue les positions en partie) par SPSA : des paires de parties entre deux copies du moteur aux réglages écartés en sens opposés, dont les scores donnent la pente à suivre. La première campagne a gagné +10 Elo (l'échelle de force des échecs) ; tu as validé ses valeurs le 3 déc. La deuxième a joué le 12 déc. sur le réseau entré le matin même (16 000 paires, 60 heures de machines de GitHub). Ses treize valeurs arrondies, le « θ », compilées dans un moteur candidat, battent le moteur actuel : **+2,11 ± 1,73 Elo (95 %) sur 33 600 parties à 8 s + 0,08 s par coup**, douze lots de parties sans écart entre eux (homogénéité, p = 0,33). **Gain démontré** au critère écrit avant le match : borne basse au-dessus de zéro (+0,38), aucun lot dont la borne haute soit sous zéro.

**La question.** Écrire le θ dans les défauts fait tomber huit tests ; changer une valeur attendue demande ton accord, et le θ n'entre pas avant ta réponse.

Les treize valeurs, du défaut actuel au θ, des marges d'élagage en centièmes de pion et des coefficients de réduction et d'historique : 99 → 97 ; 135 → 137 ; 19 ; 94 → 90 ; 5 → 4 ; 18 → 14 ; 199 → 194 ; 76 → 78 ; 232 → 225 ; 5 ; 5 960 → 5 699 ; 88 → 81 ; 103. Le match les mesure ensemble : le rôle de chacune ne change rien à la décision.

Les mots du projet : le **banc** cherche six positions fixes à profondeur fixe, son nombre de nœuds sert d'empreinte de l'arbre de recherche ; il emploie l'évaluation **faite main**, qui ne joue plus, comme les tests de recherche. Un **critère d'acceptation** est un test lancé en release par la vérification complète et la CI, pas par la suite rapide de debug ni par le **balayage de mutation**, le contrôle hebdomadaire qui modifie le code pour vérifier que les tests le voient.

**Éprouvé** dans une copie jetable : avec ces changements, `tools/verify.sh`, la vérification complète, y passe en entier. Ils attendent tels quels, sans être appliqués, dans `tools/attic/theta2-deuxieme-campagne.patch`.

**Changés dans leur code**, avant → après :
1. `sans_variable_les_reglages_valent_leur_defaut` : 99 → 97, 135 → 137, 94 → 90, 5 → 4, 18 → 14, 199 → 194, 76 → 78, 232 → 225.
2. `la_marge_de_futilite_croit_avec_la_profondeur` : 154 → 156 à la profondeur 1, 249 → 251 à la 6.
3. `les_marges_suivent_l_echelle_de_l_evaluation_qui_joue` : 18 → 14 ; au réseau 51 → 39 (14 × 2,85, tronqué ; 2,85 porte les marges à l'échelle du réseau).
4. `larbre_de_recherche_ne_bouge_pas_en_silence` : 41 521 → 41 380 nœuds au banc à la profondeur 6.
5. `chaque_parametre_d_un_etat_est_un_reglage_du_moteur` (le pilote de SPSA) : 5 960 → 5 699, 88 → 81 ; avec lui `tools/spsa/n19.txt`, l'état de départ des campagnes, qu'il exige égal aux défauts.
6. `les_extensions_singulieres_allongent_l_arbre` : avant, « avec > sans » au total des six positions du banc, profondeur 11, en debug ; après, « avec > sans » sur 102 positions, profondeur 9, critère d'acceptation.
7. `l_extension_negative_raccourcit_l_arbre` : avant, « avec < sans », six positions, profondeur 9, en debug ; après, « avec < sans », 102 positions, profondeur 10, critère d'acceptation.

**Inchangés, qui lisent la documentation** : `larbre_de_la_profondeur_7_est_celui_qu_annonce_la_doc` (le huitième qui tombe) et `les_references_du_bench_dans_la_doc_sont_a_jour` ; la référence de la profondeur 7 passe de 85 436 à 87 283 nœuds dans `README.md` et `AGENTS.md`.

**Ajouté** : 8. `chaque_extension_change_l_arbre_du_banc`, en debug : chaque extension change le nombre de nœuds du banc à la profondeur 9.

**Pourquoi 6 et 7 changent (B-0100).** Sur six positions, leur sens suivait le réglage : aucune profondeur de 9 à 11 ne les tient tous deux sous les trois jeux mesurés (les défauts d'avant la première campagne, les actuels, le θ). Sous le θ seul, d'autres profondeurs les tiendraient (12 et 9), mais sous les trois jeux à 2,7 et 3,8 % au plus près : elles retomberaient au réglage suivant. Une sonde sur 102 positions (les six et 96 du livre d'ouvertures `tools/book.epd`, une ligne sur 156) retrouve le sens prévu à chaque profondeur de 9 à 12 sous les trois jeux (test des signes, p ≤ 0,002). **La règle, commitée avant que la sonde tourne** : la profondeur la moins chère où, sous les trois jeux, le total va dans le sens du test d'au moins 3 % avec p < 0,05. Le négatif n'a à 9 que 1,5 à 1,7 % : 10 (5,9 %, 3,5 %, 7,2 %). Le singulier tient à 9 (8,2 %, 13,1 %, 15,7 %) : passé à 11 le 3 déc. parce que le premier θ le renversait à 9 sur six positions, il y revient sur 102. **Le coût** : aujourd'hui 26 s en debug pour les deux ; après, 12 s en debug (le n° 8) et 21 s en release. **Le n° 8** garde les mécanismes sous le balayage de mutation, qui ne lance pas les critères d'acceptation : les extensions n'agissent qu'à huit plis restants et plus, que les références du banc (profondeurs 6 et 7) n'atteignent pas. Il ne garde pas leur sens ; 6 et 7, si.

## Éléments cités

Préfixes : J-, une entrée du journal ; ADR- et D-, une décision ; B-, un besoin du backlog ; après « @ », l'empreinte de la version lue.
- J-2026-12-12-N@7da0bde5 — le verdict du match du θ : les douze lots, le critère, les tests qui tombent.
- J-2026-12-12-Q@10921985 — la sonde sur 102 positions, son tableau et ce qu'elle décide.
- J-2026-12-12-P@b394f682 — la même sonde, sa règle écrite avant de tourner.
- J-2026-12-12-K@b182e914 — la sonde sur les six positions du banc, qui montrait le renversement.
- ADR-0043@e50b8ec5 — mesurer un θ par un candidat compilé avec ses seules valeurs, et poser cette demande s'il gagne.
- D-0057@8685aaa2 — ta validation du 3 déc. : le premier θ, et le test des singulières passé à 11.
- ADR-0029@a59fbd45 — ta décision du 16 sept. : la cible est la force générale, et un verdict se rend à la plus longue cadence où il s'obtient.
- B-0100@ae2781fd — le besoin ouvert sur la marge du test de l'extension négative, clos si tu valides.

## Où regarder

- [Le verdict du θ, J-2026-12-12-N](https://github.com/theodubus/chess/blob/b3a3b0edcfbec329ad863988a3fa6e48f059680a/memory/journal/2026-12-8.md#j-2026-12-12-n--le-verdict-du-%CE%B8-de-la-deuxi%C3%A8me-campagne-spsa-contre-main--211--173-%C3%A0-8008-sur-33-600-parties-homog%C3%A8ne-aucun-job-contraire--gain-d%C3%A9montr%C3%A9--son-entr%C3%A9e-attend-la-demande-sur-les-tests-quil-fait-tomber-t-0056) — le tableau des douze lots et le critère appliqué.
- [La sonde sur 102 positions, J-2026-12-12-Q](https://github.com/theodubus/chess/blob/b3a3b0edcfbec329ad863988a3fa6e48f059680a/memory/journal/2026-12-8.md#j-2026-12-12-q--la-sonde-%C3%A9largie-de-b-0100-relev%C3%A9e--sur-102-positions-les-deux-signes-tiennent-de-la-profondeur-9-%C3%A0-12-sous-les-trois-jeux-de-r%C3%A9glages--lextension-n%C3%A9gative-%C3%A0-la-10-les-singuli%C3%A8res-%C3%A0-la-9-en-crit%C3%A8res-dacceptation) — les quatre profondeurs et la règle appliquée.
- [La sonde sur le banc, J-2026-12-12-K](https://github.com/theodubus/chess/blob/b3a3b0edcfbec329ad863988a3fa6e48f059680a/memory/journal/2026-12-8.md#j-2026-12-12-k--la-sonde-de-b-0100-sur-trois-jeux-de-r%C3%A9glages--sous-le-%CE%B8-de-la-deuxi%C3%A8me-campagne-les-deux-tests-de-m%C3%A9canisme-des-extensions-tombent--six-tests-au-%CE%B8-en-tout) — le renversement sur six positions.

## Options

- **Valider** : le θ entre en un commit avec ces tests, la documentation et l'état de départ des campagnes ; vérification complète, pull request fusionnée à CI verte, balayage de mutation. Effort : quelques heures de l'agent, la copie étant prête. Risque : faible, l'arbre est celui du candidat qui a gagné (87 283 nœuds au banc à la profondeur 7) ; le gain est mince. Réversible : un commit à révoquer.
- **Refuser** : rien n'entre ; le +2,1 est perdu, et le verdict s'inscrit dans le fait de la mémoire qui tient chaque réglage avec les mesures qui le bornent, pour que la campagne suivante sache ce θ mesuré sans être adopté ; 6 et 7 restent sur six positions, B-0100 se repose seul. Effort nul. Réversible : la demande se repose sur un fait nouveau.
- **Partiellement** : le θ n'entre pas sans 1 à 5, qui recopient ses valeurs, ni sans toucher 6 et 7, qui tombent sous lui. Pour garder 6 et 7 sur le banc, `refuser` en les nommant : la demande se repose avec les profondeurs qui les tiennent sous le θ seul.

## Conséquences

- Si tu valides : l'adoption dans la foulée, puis le balayage, dont l'agent écrit avant ce qu'il doit rendre ; B-0100 se clôt ; la campagne suivante part de ces valeurs. Rien n'empêche de mesurer le θ plus long ensuite.
- Si tu refuses : rien ne change dans le moteur.
- Sans réponse : le θ attend ; l'agent avance sur la série de force contre des moteurs classés et sur ta séance d'entraînement de réseaux.

## Recommandation

Valider. **Vérifié** : le gain, borne basse +0,38, aucun lot contraire ; la vérification complète de la copie ; la sonde sur les trois jeux de réglages. **Supposé** : que le θ garde son avance à cadence plus longue, la cible du projet (ADR-0029 : un verdict se rend à la plus longue cadence où il s'obtient ; pour +2 Elo, c'est 8 s + 0,08 s, plus long demanderait plusieurs fois ces 60 heures de machines) ; et qu'un passage aussi mince soit un vrai gain : à effet nul, ce critère passe à tort une fois sur quarante environ.

## Réponses possibles

- `valider` — le θ entre dans les défauts, avec les tests changés et ajouté comme décrit.
- `refuser` — les défauts restent, le verdict s'inscrit comme une borne, B-0100 se repose seul.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
