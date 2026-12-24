<!-- socle: couche=demandes zone=publique -->
# D-0111 — Approuver les fichiers protégés que pose la mise à jour du socle 0.3.3 vers 0.5.0, des notes 2026-12-24-a à 2026-12-24-j

> date : 2026-12-24

## Décision demandée

Approuver les 42 fichiers protégés que pose la mise à jour du socle lancée le 24 déc. 2026 vers 22 h 20, heure de Paris, tels que listés ci-dessous avec leur empreinte.

## Contexte

**Le projet.** chess, alias ShallowRed, est ton moteur d'échecs en Rust qui parle UCI, avec son interface ; le socle est l'outillage qui tient sa mémoire, ses hooks et ses contrôles, installé le 11 nov. 2026 et mis à jour plusieurs fois depuis, la dernière le matin du 24 déc.

**Le chantier.** Le 24 déc. vers 20 h 20, tu as demandé que la session suivante mette le socle à jour, et tu l'as lancée vers 22 h 16. L'installeur a recopié le moteur du socle, son verrou, sa CI et deux skills ; il reste ton accord, puis la fusion. Les matchs en cours sur les runners n'en dépendent pas.

**La question.** Les fichiers que le socle protège (son moteur, ses skills, son verrou, sa CI) ne changent qu'avec ton approbation : celle-ci les couvre tous, et la pull request de la branche les montre avant ta réponse.

Dix notes de version sont nouvelles, de 2026-12-24-a à 2026-12-24-j. Rien n'y change ce que l'agent peut faire seul. Une seule demande un geste :

- un défaut du socle vu ici se note désormais au backlog, et l'agent te donne un lien qui ouvre une issue déjà remplie, que tu relis et envoies. Cela remplace le fichier `.socle/retours.md` et le bloc à recopier. L'agent y a repris le seul constat qui restait à transmettre ; le fichier reste en place tant que tu n'as pas levé ta consigne du 1er déc., qui le demandait, et il te le propose à part.

Ce qui change d'autre à l'usage :

- la CI du socle ne se joue plus deux fois à chaque push d'une branche qui a sa pull request ; une branche sans pull request n'est plus jugée que par les hooks, jusqu'à ce qu'elle en ouvre une ;
- une action que tu ne peux pas encore faire, parce qu'elle attend autre chose, ne t'est plus redonnée à chaque récap ;
- à chaque commit d'une longue session, le hook dit à l'agent que sa conversation est devenue chère, sans rien refuser ;
- une mise à jour du socle fusionnée pendant qu'une passation attend ne bloque plus la reprise ;
- un commentaire à apostrophe dans un fichier de tests ne fait plus passer une fonction testée pour sans test ;
- un projet peut fixer la version d'Ubuntu de sa CI ; chess n'en fixe pas.

Les 42 fichiers : le verrou, la CI du socle, deux skills (mener un lot, mettre à jour le socle) et 38 fichiers du moteur (code, gabarits, aide et notes de version), dont un neuf, celui des défauts à envoyer. La politique, l'adaptateur, les garde-fous, `CODEOWNERS` et les réglages de Claude Code ne changent pas ; la section du socle d'`AGENTS.md` gagne la ligne sur les défauts. Le garde-fou `[direction_review] every_batches`, le nombre de lots entre deux revues de cap, reste non déclaré, à 5 par défaut, comme aux mises à jour d'avant.

## Éléments cités

- `.claude/skills/socle-batch/SKILL.md` sha256:3785d6f712897846
- `.claude/skills/socle-update/SKILL.md` sha256:f27a809f7763292a
- `.github/workflows/socle.yml` sha256:e67c94c3704fb626
- `.socle/engine.lock` sha256:a696af71294701e6
- `.socle/engine/socle/CHANGES.en.md` sha256:c57bbd93399cc61b
- `.socle/engine/socle/CHANGES.md` sha256:378c59d45eef3ae4
- `.socle/engine/socle/FORMAT.md` sha256:6fd8b0f0e79851eb
- `.socle/engine/socle/HELP.en.md` sha256:7cb76f0ce3be4d3b
- `.socle/engine/socle/HELP.md` sha256:e93cfbcb70d908e3
- `.socle/engine/socle/__init__.py` sha256:7ebd3589400f0ac4
- `.socle/engine/socle/adapters/README.md` sha256:0eeed68ea0d2f67e
- `.socle/engine/socle/checks_memory.py` sha256:990978faabca2f24
- `.socle/engine/socle/checks_ratchet.py` sha256:e0da06a33d098876
- `.socle/engine/socle/cli.py` sha256:e0afe552d5769385
- `.socle/engine/socle/consumption.py` sha256:ded0791d3b4a7d40
- `.socle/engine/socle/defects.py` sha256:072e0b7cf36a6f92
- `.socle/engine/socle/handoff.py` sha256:a7d4761e3a2d2fb3
- `.socle/engine/socle/hooks.py` sha256:22c57a01b4473c96
- `.socle/engine/socle/human.py` sha256:72f153a3a7f2fb7f
- `.socle/engine/socle/installer.py` sha256:361e2b6fc1ca56e5
- `.socle/engine/socle/language.py` sha256:3447422b765c97f5
- `.socle/engine/socle/memory.py` sha256:fe68a6f35e2cb397
- `.socle/engine/socle/messages_en.py` sha256:f5540cf2392eb24b
- `.socle/engine/socle/public_copy.py` sha256:85df12330265ef8d
- `.socle/engine/socle/report.py` sha256:b6d19b7721f5cb83
- `.socle/engine/socle/roadmap.py` sha256:ab40f5823cc49eb7
- `.socle/engine/socle/selftest.py` sha256:58304e670114adae
- `.socle/engine/socle/state.py` sha256:18336183383ca7ad
- `.socle/engine/socle/templates/AGENTS.en.md` sha256:2f2fa0aad888a7f7
- `.socle/engine/socle/templates/AGENTS.md` sha256:d16379c44bc9edb0
- `.socle/engine/socle/templates/handoff-steps.en.md` sha256:11e15879f01702b6
- `.socle/engine/socle/templates/handoff-steps.md` sha256:dbf4f2d3511e2237
- `.socle/engine/socle/templates/skills/socle-batch/SKILL.en.md` sha256:6df480ef257f3ee7
- `.socle/engine/socle/templates/skills/socle-batch/SKILL.md` sha256:3785d6f712897846
- `.socle/engine/socle/templates/skills/socle-update/SKILL.en.md` sha256:cce5aa0b26fa906c
- `.socle/engine/socle/templates/skills/socle-update/SKILL.md` sha256:f27a809f7763292a
- `.socle/engine/socle/templates/socle-with-copy.en.yml` sha256:1c77ca12f273ea61
- `.socle/engine/socle/templates/socle-with-copy.yml` sha256:fc09f111cc949621
- `.socle/engine/socle/templates/socle.en.yml` sha256:4799104846fc8533
- `.socle/engine/socle/templates/socle.yml` sha256:81068a4aab296a72
- `.socle/engine/socle/tests_reader.py` sha256:113ea9fbf94989e6
- `.socle/engine/socle/utils.py` sha256:78897a2a2b9bd5cc

## Où regarder

- [Les notes de version du socle](https://github.com/theodubus/socle/blob/39aed0122c117f79091498974bbabe0b4f201d8b/socle/CHANGES.md) : les dix notes, de 2026-12-24-a à 2026-12-24-j, en tête du fichier ; 2026-12-24-j est la seule qui demande un geste, 2026-12-24-g change la CI.
- [Le diff de la branche](https://github.com/theodubus/chess/compare/main...claude/vibrant-tesla-zh0p23) : chaque fichier, tel qu'il entrerait.

## Options

- **Valider** : les 42 fichiers sont approuvés, la CI du socle les admet, et l'agent fusionne la pull request à CI verte. Effort nul ; risque, celui d'une version du socle que tu as publiée ; réversible par une autre mise à jour.
- **Refuser** : ces fichiers sortent de la branche, et chess garde le socle 0.3.3. Effort nul, aucun risque ; réversible, la mise à jour restant à relancer.

## Conséquences

Si tu valides : l'agent fusionne la pull request à CI verte par un commit de fusion, et reprend les travaux, en commençant par le verdict du dernier réseau entraîné. Si tu refuses : les fichiers sortent de la branche, et les travaux reprennent sur le socle 0.3.3. Sans réponse : la pull request reste ouverte et rouge sur le seul contrôle `protege.fichiers`, et les matchs continuent.

## Recommandation

Valider. Vérifié : l'installeur a gardé la politique, l'adaptateur et les garde-fous du projet ; son audit passe tous les contrôles du socle, sauf `protege.fichiers`, qui attend cette réponse ; le format, clippy et les tests du projet passent sur l'arbre mis à jour. Supposé : que les notes de version disent tout ce que changent ces fichiers, que l'agent a parcourus sans les relire ligne à ligne.

## Réponses possibles

- `valider` — les 42 fichiers sont approuvés ; l'agent fusionne la pull request à CI verte.
- `refuser` — les fichiers protégés sortent de la branche ; chess garde le socle 0.3.3.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
