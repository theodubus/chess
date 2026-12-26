<!-- socle: couche=demandes zone=publique -->
# D-0127 — Approuver les fichiers protégés que pose la mise à jour du socle 0.5.0 vers 0.6.0, des notes 2026-12-24-k à 2026-12-26-e

> date : 2026-12-26

## Décision demandée

Approuver les 31 fichiers protégés que pose la mise à jour du socle lancée le 26 déc. 2026 vers 17 h 15, heure de Paris, tels que listés ci-dessous avec leur empreinte.

## Contexte

**Le projet.** chess, alias ShallowRed, est ton moteur d'échecs en Rust qui parle UCI, avec son interface ; le socle est l'outillage qui tient sa mémoire, ses hooks et ses contrôles, installé le 11 nov. 2026 et mis à jour plusieurs fois depuis, la dernière le 24 déc.

**Le chantier.** Le 26 déc. vers 16 h 54, tu as demandé que la session suivante ne fasse que cette mise à jour, puis prépare une passation manuelle. L'installeur a recopié le moteur du socle, son verrou et deux skills ; il reste ton accord, puis la fusion. Les matchs et la campagne de réglage en cours sur GitHub n'en dépendent pas.

**La question.** Les fichiers que le socle protège (son moteur, ses skills, son verrou, sa CI) ne changent qu'avec ton approbation : celle-ci les couvre tous, et la pull request de la branche les montre avant ta réponse.

Treize notes de version sont nouvelles, de 2026-12-24-k à 2026-12-26-e. Trois demandent un geste :

- **la fusion par l'agent n'est plus vérifiée par Claude Code**, le seul point qui touche à ce que l'agent fait sans toi. Ta politique permet déjà à l'agent de fusionner sa propre pull request à CI verte. En mode automatique, Claude Code jugeait encore chaque fusion, et la refusait parfois sans que personne puisse répondre. Le hook du socle l'autorise désormais à sa place, pour cette seule commande, sur un commit que la session a poussé, quand GitHub dit tous ses contrôles réussis ; au moindre doute, Claude Code juge comme avant. Ni la revue ni les demandes en attente ne sont vérifiées là : l'agent en répond. Pour reprendre la main, retire la ligne `tools` de la section `[irreversible]` de `.socle/policy.toml` : la fusion te revient alors entièrement ;
- **une branche que l'agent garde ne t'est plus redonnée** à chaque démarrage : l'entrée du backlog qui dit pourquoi la nomme. C'est fait pour `proto/c5-l16x32` et `reseau/b22`, qui sortent de ta liste ;
- **une parole qui ne vaut que pour une session** ne devient plus une consigne permanente. L'agent te propose à part de lever une consigne du 2 déc. sur tes crédits de la semaine, que tes paroles d'aujourd'hui contredisent.

Ce qui change d'autre à l'usage :

- l'agent peut fusionner sa pull request même s'il a déjà commité le travail suivant ;
- un défaut du socle que tu as envoyé sort seul de ta liste, sans que tu aies à le dire ;
- la fin de tour ne dit plus périmée une passation déjà fusionnée ;
- les instructions disent d'avance à l'agent qu'un commit se lance dans sa propre commande.

Les 31 fichiers : le verrou, deux skills (mener un lot, poser une demande) et 28 fichiers du moteur (code, gabarits, aide et notes de version) ; aucun n'est nouveau, aucun n'est supprimé. La politique, l'adaptateur, les garde-fous, la CI, `CODEOWNERS` et les réglages de Claude Code ne changent pas. La section du socle d'`AGENTS.md` grossit de 257 octets ; l'agent a resserré deux passages du texte propre au projet, déjà dits ailleurs, pour tenir dans le budget du fichier. Le garde-fou `[direction_review] every_batches`, le nombre de lots entre deux revues de cap, reste non déclaré, à sa valeur par défaut, comme aux mises à jour d'avant.

## Éléments cités

- `.claude/skills/socle-batch/SKILL.md` sha256:7c81c137b2188cd9
- `.claude/skills/socle-request/SKILL.md` sha256:59f5708231508fa0
- `.socle/engine.lock` sha256:03dd4dd9cd45aa87
- `.socle/engine/socle/CHANGES.en.md` sha256:2771ab50825fe01c
- `.socle/engine/socle/CHANGES.md` sha256:db109328b7e659ca
- `.socle/engine/socle/FORMAT.md` sha256:80244669249896fe
- `.socle/engine/socle/HELP.en.md` sha256:8cdf017484fa2840
- `.socle/engine/socle/HELP.md` sha256:bd9d707be50b3112
- `.socle/engine/socle/__init__.py` sha256:db100fe262885809
- `.socle/engine/socle/adapters/README.md` sha256:cd8bb2dd01e79629
- `.socle/engine/socle/branches.py` sha256:ecda5b3dfaada832
- `.socle/engine/socle/checks_memory.py` sha256:d447bc8d7a80716a
- `.socle/engine/socle/cli.py` sha256:b9d9de7a44e4c017
- `.socle/engine/socle/config.py` sha256:1a133d58b96accdf
- `.socle/engine/socle/defects.py` sha256:b319302566a8f23a
- `.socle/engine/socle/handoff.py` sha256:5195aa4048fedf48
- `.socle/engine/socle/hooks.py` sha256:90e6fb45f98bc349
- `.socle/engine/socle/human.py` sha256:0b998ab46da9eb58
- `.socle/engine/socle/installer.py` sha256:cd42438e5b6060bc
- `.socle/engine/socle/memory.py` sha256:c30901225ad3eaf6
- `.socle/engine/socle/messages_en.py` sha256:59a3148db70560df
- `.socle/engine/socle/selftest.py` sha256:7a1c080ac26e0ac9
- `.socle/engine/socle/state.py` sha256:75e9a77b8db244d7
- `.socle/engine/socle/templates/AGENTS.en.md` sha256:231b8a8adb1d186a
- `.socle/engine/socle/templates/AGENTS.md` sha256:cba4431d455d486a
- `.socle/engine/socle/templates/skills/socle-batch/SKILL.en.md` sha256:9944806e3881688c
- `.socle/engine/socle/templates/skills/socle-batch/SKILL.md` sha256:7c81c137b2188cd9
- `.socle/engine/socle/templates/skills/socle-request/SKILL.en.md` sha256:d223b8bb0243c2bf
- `.socle/engine/socle/templates/skills/socle-request/SKILL.md` sha256:59f5708231508fa0
- `.socle/engine/socle/tests_reader.py` sha256:d8e7f246181b8285
- `.socle/engine/socle/versions.py` sha256:7044a04f0f7acc7c

## Où regarder

- [Les notes de version du socle](https://github.com/theodubus/socle/blob/7987a645b774c76504fb7e45d4ae7c78e8a87775/socle/CHANGES.md) : les treize notes de la version 0.6.0, en tête du fichier ; 2026-12-26-e est celle de la fusion par l'agent.
- [Le diff de la branche](https://github.com/theodubus/chess/compare/main...claude/funny-johnson-t1w1uo) : chaque fichier, tel qu'il entrerait.

## Options

- **Valider** : les 31 fichiers sont approuvés, la CI du socle les admet, et l'agent fusionne la pull request à CI verte. Effort nul ; risque, celui d'une version du socle que tu as publiée, et d'une fusion que Claude Code ne relit plus ; réversible par une autre mise à jour, ou par ta politique pour la fusion seule.
- **Refuser** : ces fichiers sortent de la branche, et chess garde le socle 0.5.0. Effort nul, aucun risque ; réversible, la mise à jour restant à relancer.

## Conséquences

Si tu valides : l'agent fusionne la pull request à CI verte par un commit de fusion, et la passation manuelle attend ton « reprends » dans une session neuve. Si tu refuses : les fichiers sortent de la branche, et les travaux reprennent sur le socle 0.5.0. Sans réponse : la pull request reste ouverte et rouge sur le seul contrôle `protege.fichiers` ; les matchs et la campagne continuent.

## Recommandation

Valider. Vérifié : l'installeur a gardé la politique, l'adaptateur et les garde-fous du projet sans un octet changé ; les contrôles du socle passent tous, sauf `protege.fichiers`, qui attend cette réponse ; le changement des hooks, relu, n'autorise que la fusion décrite plus haut. Supposé : que les notes de version disent tout ce que changent les autres fichiers, que l'agent a parcourus sans les relire ligne à ligne.

## Réponses possibles

- `valider` — les 31 fichiers sont approuvés ; l'agent fusionne la pull request à CI verte.
- `refuser` — les fichiers protégés sortent de la branche ; chess garde le socle 0.5.0.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
