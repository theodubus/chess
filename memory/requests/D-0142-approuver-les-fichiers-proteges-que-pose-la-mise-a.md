<!-- socle: couche=demandes zone=publique -->
# D-0142 — Approuver les fichiers protégés que pose la mise à jour du socle 0.7.0 vers 0.8.1, des notes 2026-12-29-a à 2027-01-02-a

> date : 2027-01-02

## Décision demandée

Approuver les 37 fichiers protégés que pose la mise à jour du socle lancée le 2 janv. 2027 vers 13 h 20, heure de Paris, tels que listés ci-dessous avec leur empreinte.

## Contexte

**Le projet.** chess, alias ShallowRed, est ton moteur d'échecs en Rust qui parle UCI, avec son interface ; le socle est l'outillage qui tient sa mémoire, ses hooks et ses contrôles, installé le 11 nov. 2026 et mis à jour plusieurs fois depuis, la dernière le 29 déc.

**Le chantier.** Le 2 janv. à 13 h 16, tu as demandé une session qui ne fasse que cette mise à jour, puis une passation manuelle. L'installeur a recopié le moteur du socle, son verrou et un skill ; il reste ton accord, puis la fusion. Les matchs en cours sur GitHub n'en dépendent pas.

**La question.** Les fichiers que le socle protège (son moteur, ses skills, son verrou, sa CI) ne changent qu'avec ton approbation : celle-ci les couvre tous, et la pull request de la branche les montre avant ta réponse.

Dix-huit notes de version sont nouvelles, de 2026-12-29-a à 2027-01-02-a. Aucune ne demande de geste à chess, et aucune n'élargit ce que l'agent fait sur le dépôt sans toi.

Ce qui change à l'usage :

- **un commit fait pendant qu'un push se vérifie ne part plus sans avoir été jugé** : le push est refusé et se relance. C'est la correction du défaut que tu avais envoyé le 29 déc. ;
- **une session devenue trop lourde le dit mieux à l'agent** : le rappel lui arrive avec le résultat de son commit, une fois au passage du seuil puis tous les 125 000 jetons, au lieu d'une ligne répétée à chaque commit, qu'il finissait par ne plus lire. Rien n'est refusé ;
- **une valeur attendue changée dans une table écrite sur plusieurs lignes se signale** : une constante de test comme celles de chess, un cas par ligne, échappait à cet avertissement ;
- **« reprends » sans passation archive aussi la session d'avant**, même si une question t'y attendait, et te la redit ;
- la feuille de route dit d'un jalon fini qu'il est à clore ;
- le plafond de la semaine qui retient une session programmée passe de 75 à 80 % par défaut ; le tien, 85 %, est écrit dans ta politique et ne bouge pas.

Les autres notes touchent JavaScript, Ruby, Python, les projets à copie publique, l'installation dans un dépôt vide, ou un balayage de mutation que chess n'emploie pas.

Les 37 fichiers : le verrou, un skill (passer la main) et 35 fichiers du moteur (code, gabarits, documentation et notes de version) ; aucun n'est nouveau, aucun n'est supprimé. Un fichier neuf, non protégé, arrive avec eux : les règles de protection de `main` prêtes à importer dans GitHub. Tu n'as rien à en faire, `main` est déjà protégée. La politique, l'adaptateur, les garde-fous, la CI, `CODEOWNERS`, les réglages de Claude Code et `AGENTS.md` ne changent pas. Le garde-fou `[direction_review] every_batches`, le nombre de lots entre deux revues de cap, reste non déclaré, à sa valeur par défaut, comme aux mises à jour d'avant.

## Éléments cités

- `.claude/skills/socle-handoff/SKILL.md` sha256:2d27b12990ff5f94
- `.socle/engine.lock` sha256:5e4f96ef112fc49f
- `.socle/engine/socle/CHANGES.en.md` sha256:70f47ad4e5c7f15e
- `.socle/engine/socle/CHANGES.md` sha256:056869420841cc3b
- `.socle/engine/socle/FORMAT.md` sha256:ea70793d97109576
- `.socle/engine/socle/HELP.en.md` sha256:183d82f3645c0f46
- `.socle/engine/socle/HELP.md` sha256:c28cfe76bb9ef51b
- `.socle/engine/socle/HOW-IT-WORKS.en.md` sha256:22847188f3b8ae01
- `.socle/engine/socle/HOW-IT-WORKS.md` sha256:0f1c69e3775f83f5
- `.socle/engine/socle/REFERENCE.en.md` sha256:f40958c0516df925
- `.socle/engine/socle/REFERENCE.md` sha256:1283953051bdcde2
- `.socle/engine/socle/__init__.py` sha256:5082df6354874b0c
- `.socle/engine/socle/adapters/README.md` sha256:373d04a0a1b18a5c
- `.socle/engine/socle/adapters/javascript.toml` sha256:2d1e66d279db9e89
- `.socle/engine/socle/adapters/ruby.toml` sha256:37cb51aaff132e61
- `.socle/engine/socle/checks_memory.py` sha256:26c93a13e36dd181
- `.socle/engine/socle/checks_tests.py` sha256:c816cd7ab5782791
- `.socle/engine/socle/config.py` sha256:c4a025e49c6042ed
- `.socle/engine/socle/consumption.py` sha256:3f719ca1aecb085c
- `.socle/engine/socle/handoff.py` sha256:c3702ee453b86505
- `.socle/engine/socle/hooks.py` sha256:3a6bfe24b975fb2e
- `.socle/engine/socle/installer.py` sha256:e650f32989c92488
- `.socle/engine/socle/links.py` sha256:edb3734de5b07455
- `.socle/engine/socle/messages_en.py` sha256:ab4cd7be64ffdf8e
- `.socle/engine/socle/mutation.py` sha256:fcc921100bbc4022
- `.socle/engine/socle/public_copy.py` sha256:3cbc13317eea6e40
- `.socle/engine/socle/review.py` sha256:6d40a32902d52da3
- `.socle/engine/socle/roadmap.py` sha256:b92fdea34baf6e12
- `.socle/engine/socle/selftest.py` sha256:a195e5d143c346da
- `.socle/engine/socle/state.py` sha256:7c433f20eaaed1de
- `.socle/engine/socle/templates/policy.en.toml` sha256:aa94e2a5b6c5913d
- `.socle/engine/socle/templates/policy.toml` sha256:cc1367a940c00841
- `.socle/engine/socle/templates/skills/socle-handoff/SKILL.en.md` sha256:23278a87889b5014
- `.socle/engine/socle/templates/skills/socle-handoff/SKILL.md` sha256:2d27b12990ff5f94
- `.socle/engine/socle/tests_reader.py` sha256:a4e7b3ca9ee24756
- `.socle/engine/socle/utils.py` sha256:f3f4966473427f52
- `.socle/engine/socle/verification.py` sha256:7fb283b9d2ad234c

## Où regarder

- [Les notes de version du socle](https://github.com/theodubus/socle/blob/d74941152c174d94943955163f1595dfbb52eb98/socle/CHANGES.md) : les dix-huit notes des versions 0.7.1 à 0.8.1, en tête du fichier ; 2026-12-29-b est celle du push, 2026-12-30-b celle de la session trop lourde.
- [Le diff de la branche](https://github.com/theodubus/chess/compare/main...claude/modest-heisenberg-2d88zo) : chaque fichier, tel qu'il entrerait.

## Options

- **Valider** : les 37 fichiers sont approuvés, la CI du socle les admet, et l'agent fusionne la pull request à CI verte. Effort nul ; risque, celui d'une version du socle que tu as publiée ; réversible par une autre mise à jour.
- **Refuser** : ces fichiers sortent de la branche, et chess garde le socle 0.7.0. Effort nul, aucun risque ; réversible, la mise à jour restant à relancer.

## Conséquences

Si tu valides : la session qui lit ta réponse la consigne et fusionne la pull request à CI verte par un commit de fusion, et la passation manuelle attend ton « reprends » dans une session neuve. Si tu refuses : les fichiers sortent de la branche, et les travaux reprennent sur le socle 0.7.0. Sans réponse : la pull request reste ouverte et rouge sur le seul contrôle `protege.fichiers` ; les matchs continuent.

## Recommandation

Valider. Vérifié : l'installeur a gardé la politique, l'adaptateur et les garde-fous du projet sans un octet changé ; la copie installée est celle de la version publiée, au fichier près ; les contrôles rapides passent tous, sauf `protege.fichiers`, qui attend cette réponse ; le changement des hooks, relu, n'autorise rien de plus à l'agent. Supposé : que les notes de version disent tout ce que changent les fichiers que l'agent n'a pas relus ligne à ligne, l'auto-test du socle, les textes anglais et la documentation.

## Réponses possibles

- `valider` — les 37 fichiers sont approuvés ; l'agent fusionne la pull request à CI verte.
- `refuser` — les fichiers protégés sortent de la branche ; chess garde le socle 0.7.0.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
