<!-- socle: couche=demandes zone=publique -->
# D-0104 — Approuver les fichiers protégés que pose la mise à jour du socle 0.2.0 vers 0.3.0, des notes 2026-12-21-o à 2026-12-22-j

> date : 2026-12-22

## Décision demandée

Approuver les 28 fichiers protégés que pose la mise à jour du socle lancée le 22 déc. 2026 vers 20 h 10, heure de Paris, tels que listés ci-dessous avec leur empreinte.

## Contexte

**Le projet.** chess, alias ShallowRed, est ton moteur d'échecs en Rust qui parle UCI, avec son interface ; le socle est l'outillage qui tient sa mémoire, ses hooks et ses contrôles, installé le 11 nov. 2026 et mis à jour plusieurs fois depuis, la dernière dans la nuit du 21 au 22 déc.

**Le chantier.** Le 22 déc. vers 18 h 43, tu as demandé que la session suivante mette le socle à jour avant que les travaux reprennent, et tu l'as lancée vers 20 h 07. L'installeur a recopié le moteur du socle, son verrou et deux skills ; il reste ton accord, puis la fusion. Les matchs en cours sur les runners n'en dépendent pas.

**La question.** Les fichiers que le socle protège (son moteur, ses skills, son verrou) ne changent qu'avec ton approbation : celle-ci les couvre tous, et la pull request de la branche les montre avant ta réponse.

Onze notes de version sont nouvelles, de 2026-12-21-o à 2026-12-22-j. Une seule demande un geste, 2026-12-22-i : remplir ou retirer ce qu'une entrée de la mémoire aurait gardé de son gabarit ; chess n'en a aucune, le contrôle nouveau n'en refusant pas une.

Ce qui change à l'usage :

- le socle porte désormais de vrais numéros de version. À chaque démarrage, l'état lit les numéros publiés, par une requête au dépôt public du socle, cinq secondes au plus, et l'agent te dit en une ligne quand une mise à jour vaut la peine ; il ne la lance pas sans toi ;
- « manuel » ou « auto », dit une fois, ne change plus le mode de passation d'une session à l'autre : il ne vaut que pour cette fois ;
- l'agent peut corriger le titre et la description de sa pull request, et rien d'autre d'elle ;
- un garde-fou à assouplir se pousse sous sa demande en attente, que tu lis dans la pull request ; la CI le refuse jusqu'à ta réponse ;
- au démarrage, aucune de tes consignes n'est plus coupée tant qu'un titre de fait ou de décision s'affiche ;
- les sessions finies s'archivent dans plus de cas, et la branche d'une pull request pas encore fusionnée ne se supprime plus.

Les 28 fichiers : le verrou, deux skills (la passation, la mise à jour) et 25 fichiers du moteur (code, dont un module neuf pour les numéros de version, gabarits, aide et notes de version). La politique, l'adaptateur, les garde-fous, les réglages de Claude Code, la CI du socle, `CODEOWNERS` et la section du socle d'`AGENTS.md` ne changent pas. Le garde-fou `[direction_review] every_batches`, le nombre de lots entre deux revues de cap, reste non déclaré, à 5 par défaut, comme aux deux mises à jour d'avant.

## Éléments cités

- `.claude/skills/socle-handoff/SKILL.md` sha256:19994f63730dfe0a
- `.claude/skills/socle-update/SKILL.md` sha256:3123e42aa5c72341
- `.socle/engine.lock` sha256:23e2490e266ed4fa
- `.socle/engine/socle/CHANGES.en.md` sha256:33e78e817da31cbc
- `.socle/engine/socle/CHANGES.md` sha256:8a11988daaa5f3be
- `.socle/engine/socle/FORMAT.md` sha256:a96e2e45363f1fc0
- `.socle/engine/socle/HELP.en.md` sha256:6da0ad8958fe2cae
- `.socle/engine/socle/HELP.md` sha256:991ff7323f2f98ed
- `.socle/engine/socle/__init__.py` sha256:62fb3dddc9ad91d6
- `.socle/engine/socle/branches.py` sha256:874c96ba22db08a1
- `.socle/engine/socle/checks_memory.py` sha256:ba24b739df9b6a9c
- `.socle/engine/socle/checks_ratchet.py` sha256:3ef7ff2ac4445a8d
- `.socle/engine/socle/cli.py` sha256:62755a593143a308
- `.socle/engine/socle/config.py` sha256:ea34ec2f605a490c
- `.socle/engine/socle/handoff.py` sha256:8010a1aeb5afa5b9
- `.socle/engine/socle/hooks.py` sha256:d2820ca745a5c48e
- `.socle/engine/socle/human.py` sha256:e5f48b7778ee8c33
- `.socle/engine/socle/installer.py` sha256:a6024b7dcbcb9f24
- `.socle/engine/socle/messages_en.py` sha256:8c1895da2b50a79a
- `.socle/engine/socle/selftest.py` sha256:1edd83052cc010ac
- `.socle/engine/socle/state.py` sha256:2d2ec897e6ae86d8
- `.socle/engine/socle/templates/handoff-steps.en.md` sha256:4b69d012834f8fb2
- `.socle/engine/socle/templates/handoff-steps.md` sha256:f466946a894ce75e
- `.socle/engine/socle/templates/skills/socle-handoff/SKILL.en.md` sha256:b7d0b21b7d4103bc
- `.socle/engine/socle/templates/skills/socle-handoff/SKILL.md` sha256:19994f63730dfe0a
- `.socle/engine/socle/templates/skills/socle-update/SKILL.en.md` sha256:8489a41d347aa4b8
- `.socle/engine/socle/templates/skills/socle-update/SKILL.md` sha256:3123e42aa5c72341
- `.socle/engine/socle/versions.py` sha256:ccefb919e78e479a
- D-0103@2bb6a674 — ta décision du 22 déc. : la session suivante met à jour le socle, et les travaux reprennent après.

## Où regarder

- [Les notes de version du socle](https://github.com/theodubus/socle/blob/fcc7aba/socle/CHANGES.md) : les onze notes, de 2026-12-21-o à 2026-12-22-j, en tête du fichier ; seule 2026-12-22-i demande un geste.
- [Le diff de la branche](https://github.com/theodubus/chess/compare/main...claude/busy-feynman-45aqkm) : chaque fichier, tel qu'il entrerait.

## Options

- **Valider** : les 28 fichiers sont approuvés, la CI du socle les admet, et l'agent fusionne la pull request à CI verte. Effort nul ; risque, celui d'une version du socle que tu as publiée ; réversible par une autre mise à jour.
- **Refuser** : ces fichiers sortent de la branche, et chess garde le socle de la nuit dernière. Effort nul, aucun risque ; réversible, la mise à jour restant à relancer.

## Conséquences

Si tu valides : l'agent fusionne la pull request à CI verte par un commit de fusion, puis reprend les travaux : les huit derniers jobs du premier candidat de l'écran, puis le verdict de la troisième campagne de réglages. Si tu refuses : les fichiers sortent de la branche, et les travaux reprennent sur le socle d'avant. Sans réponse : la pull request reste ouverte et rouge sur le seul contrôle `protege.fichiers`.

## Recommandation

Valider. Vérifié : l'installeur a gardé la politique, l'adaptateur et les garde-fous du projet ; son audit passe tous les contrôles du socle, sauf `protege.fichiers`, qui attend cette réponse ; le format, clippy et les tests du projet passent sur l'arbre mis à jour. Supposé : que les notes de version disent tout ce que changent ces fichiers, que l'agent a parcourus sans les relire ligne à ligne.

## Réponses possibles

- `valider` — les 28 fichiers sont approuvés ; l'agent fusionne la pull request à CI verte, puis reprend les travaux.
- `refuser` — les fichiers protégés sortent de la branche ; chess garde le socle de la nuit du 21 au 22 déc.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
