<!-- socle: couche=demandes zone=publique -->
# D-0134 — Approuver les fichiers protégés que pose la mise à jour du socle 0.6.0 vers 0.7.0, des notes 2026-12-28-a à 2026-12-28-g

> date : 2026-12-28

## Décision demandée

Approuver les 37 fichiers protégés que pose la mise à jour du socle lancée le 29 déc. 2026 vers 0 h 35, heure de Paris, tels que listés ci-dessous avec leur empreinte.

## Contexte

**Le projet.** chess, alias ShallowRed, est ton moteur d'échecs en Rust qui parle UCI, avec son interface ; le socle est l'outillage qui tient sa mémoire, ses hooks et ses contrôles, installé le 11 nov. 2026 et mis à jour plusieurs fois depuis, la dernière le 26 déc.

**Le chantier.** Le 29 déc. à 0 h 26, tu as demandé qu'une session parte aussitôt pour cette mise à jour, et qu'elle programme ensuite celle de 5 h 40. L'installeur a recopié le moteur du socle, son verrou et deux skills ; il reste ton accord, puis la fusion. Les matchs en cours sur GitHub et la session de 5 h 40 n'en dépendent pas.

**La question.** Les fichiers que le socle protège (son moteur, ses skills, son verrou, sa CI) ne changent qu'avec ton approbation : celle-ci les couvre tous, et la pull request de la branche les montre avant ta réponse.

Sept notes de version sont nouvelles, de 2026-12-28-a à 2026-12-28-g. Une seule demandait un geste, vérifier que les renvois du projet vers le guide du socle tiennent encore : ils tiennent, rien n'a changé.

Le seul point qui touche à ce que l'agent fait sans toi :

- **la fusion par l'agent marche enfin sur chess.** Tu l'avais approuvée le 26 déc. : le hook du socle autorise lui-même l'agent à fusionner sa propre pull request, CI verte, sans que Claude Code la juge. Elle ne se déclenchait jamais ici, parce que la CI de chess saute sur chaque commit des travaux réservés aux pull requests ou à `main`, et que le hook voulait « réussi » partout. Un travail sauté ne la retient plus, si au moins un autre a réussi ; un échec, une annulation ou un travail en cours la retiennent toujours, et l'agent sait désormais lequel. C'est la correction du défaut que tu avais envoyé.

Ce qui change d'autre à l'usage :

- un défaut du socle déjà reçu ne t'est plus redemandé : la fin de tour le refuse. C'est l'autre défaut que tu avais envoyé ;
- une version du socle qui vaut la peine se dit dans chaque récap, juste avant « Pour toi : », jusqu'à ce que tu la lances ou l'écartes ;
- quand une décision te revient, l'agent mène d'abord ce qui n'en dépend pas, au lieu de s'arrêter aussitôt ;
- la revue de cap, qui juge si l'effort va vers le but du projet, compte aussi les lots restés ouverts pendant la précédente, et vient donc un peu plus tôt ;
- la reprise retrouve et archive les sessions finies de chess même derrière celles de tes autres projets ;
- la documentation du socle se range en quatre textes ; le guide ne garde que tes gestes à toi, et le détail passe dans deux textes neufs.

Les 37 fichiers : le verrou, deux skills (la revue de cap, poser une demande) et 34 fichiers du moteur (code, gabarits, documentation et notes de version) ; quatre sont nouveaux, tous de la documentation, aucun n'est supprimé. La politique, l'adaptateur, les garde-fous, la CI, `CODEOWNERS` et les réglages de Claude Code ne changent pas. La section du socle d'`AGENTS.md` change de trois lignes. Le garde-fou `[direction_review] every_batches`, le nombre de lots entre deux revues de cap, reste non déclaré, à sa valeur par défaut, comme aux mises à jour d'avant.

## Éléments cités

- `.claude/skills/socle-direction-review/SKILL.md` sha256:7c9436a070dbe0da
- `.claude/skills/socle-request/SKILL.md` sha256:d038dd232c4cbda7
- `.socle/engine.lock` sha256:7718e6e1fbcf4734
- `.socle/engine/socle/CHANGES.en.md` sha256:e97295ad69396121
- `.socle/engine/socle/CHANGES.md` sha256:2a686b2e844fd7a0
- `.socle/engine/socle/FORMAT.md` sha256:82bd19b1a3d65316
- `.socle/engine/socle/HELP.en.md` sha256:e0ead8d65fc5cd12
- `.socle/engine/socle/HELP.md` sha256:99de133a3fc5c646
- `.socle/engine/socle/HOW-IT-WORKS.en.md` sha256:c7e355ebb577214e
- `.socle/engine/socle/HOW-IT-WORKS.md` sha256:aeac620bc3f9d8b9
- `.socle/engine/socle/REFERENCE.en.md` sha256:e85742b20751da3a
- `.socle/engine/socle/REFERENCE.md` sha256:1e21d7b344037880
- `.socle/engine/socle/__init__.py` sha256:6008ce80b665154a
- `.socle/engine/socle/adapters/README.md` sha256:7be90470a8b8ecc6
- `.socle/engine/socle/checks_tests.py` sha256:1242bccbacb36a7e
- `.socle/engine/socle/cli.py` sha256:a2a65c9797492335
- `.socle/engine/socle/defects.py` sha256:96d1189eb517fdc5
- `.socle/engine/socle/direction.py` sha256:7ff6c3f343f21858
- `.socle/engine/socle/handoff.py` sha256:fb07543acd81a759
- `.socle/engine/socle/hooks.py` sha256:94a2e8926bacf1f3
- `.socle/engine/socle/installer.py` sha256:792175b843e25ddf
- `.socle/engine/socle/language.py` sha256:5d2f0a9d6012b6ea
- `.socle/engine/socle/memory.py` sha256:1d3233246c64f67c
- `.socle/engine/socle/messages_en.py` sha256:47933e8d8ac75e40
- `.socle/engine/socle/public_copy.py` sha256:4b9360c890be0f27
- `.socle/engine/socle/selftest.py` sha256:4a56c4195b4577ff
- `.socle/engine/socle/sessions.py` sha256:1229df88ced830a2
- `.socle/engine/socle/state.py` sha256:27671cea08079a03
- `.socle/engine/socle/templates/AGENTS.en.md` sha256:9476e50476f57fec
- `.socle/engine/socle/templates/AGENTS.md` sha256:db4429db27ff9473
- `.socle/engine/socle/templates/handoff-steps.en.md` sha256:6c4428fa1b61c652
- `.socle/engine/socle/templates/handoff-steps.md` sha256:5d6693daf99ba7a9
- `.socle/engine/socle/templates/skills/socle-direction-review/SKILL.en.md` sha256:ae64a0ca7bb02337
- `.socle/engine/socle/templates/skills/socle-direction-review/SKILL.md` sha256:7c9436a070dbe0da
- `.socle/engine/socle/templates/skills/socle-request/SKILL.en.md` sha256:a9abdf7ae4dc5320
- `.socle/engine/socle/templates/skills/socle-request/SKILL.md` sha256:d038dd232c4cbda7
- `.socle/engine/socle/versions.py` sha256:a89460a86f85f985

## Où regarder

- [Les notes de version du socle](https://github.com/theodubus/socle/blob/13d5514107d847c108728e6699e5411d1f52131d/socle/CHANGES.md) : les sept notes de la version 0.7.0, en tête du fichier ; 2026-12-28-f est celle de la fusion par l'agent.
- [Le diff de la branche](https://github.com/theodubus/chess/compare/main...claude/beautiful-dijkstra-hrntxe) : chaque fichier, tel qu'il entrerait.

## Options

- **Valider** : les 37 fichiers sont approuvés, la CI du socle les admet, et l'agent fusionne la pull request à CI verte. Effort nul ; risque, celui d'une version du socle que tu as publiée, et d'une fusion que Claude Code ne relit plus ; réversible par une autre mise à jour, ou par ta politique pour la fusion seule (la ligne `tools` de la section `[irreversible]` de `.socle/policy.toml`).
- **Refuser** : ces fichiers sortent de la branche, et chess garde le socle 0.6.0. Effort nul, aucun risque ; réversible, la mise à jour restant à relancer.

## Conséquences

Si tu valides : la session qui lit ta réponse la consigne et fusionne la pull request à CI verte par un commit de fusion. Si tu refuses : les fichiers sortent de la branche, et les travaux continuent sur le socle 0.6.0. Sans réponse : la pull request reste ouverte et rouge sur le seul contrôle `protege.fichiers` ; la session de 5 h 40 continue dessus et fait le reste de son travail, mais ce qu'elle y ajoute ne se fusionne qu'après ta réponse. Les matchs continuent.

## Recommandation

Valider. Vérifié : l'installeur a gardé la politique, l'adaptateur et les garde-fous du projet sans un octet changé ; la copie installée est celle de la version publiée ; les contrôles rapides passent tous, sauf `protege.fichiers`, qui attend cette réponse ; le changement des hooks, relu, n'élargit que la fusion décrite plus haut. Supposé : que les notes de version disent tout ce que changent les fichiers que l'agent n'a pas relus ligne à ligne, l'auto-test du socle, les textes anglais et la documentation.

## Réponses possibles

- `valider` — les 37 fichiers sont approuvés ; l'agent fusionne la pull request à CI verte.
- `refuser` — les fichiers protégés sortent de la branche ; chess garde le socle 0.6.0.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
