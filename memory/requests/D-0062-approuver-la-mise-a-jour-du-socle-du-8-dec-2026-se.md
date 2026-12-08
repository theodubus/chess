<!-- socle: couche=demandes zone=publique -->
# D-0062 — Approuver la mise à jour du socle du 8 déc. 2026 : ses 38 fichiers protégés

> date : 2026-12-08

## Décision demandée

Approuver les 38 fichiers protégés que pose la mise à jour du socle lancée
le 8 déc. 2026 au matin sur ton prompt, tels que listés ci-dessous avec
leur empreinte.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust, avec son
interface, que tu développes avec un agent ; le socle est l'outil qui
tient sa mémoire, ses contrôles et ses hooks, installé le 11 nov. 2026
et mis à jour plusieurs fois depuis, la dernière le 30 nov. au soir.

**Le chantier.** Le lot du sondage des tables de finales, clos le 5 déc.
sur un refus par son critère, a été fusionné le même jour avec sa
passation ; tu as ensuite donné, le 8 déc. au matin, un prompt de mise à
jour du socle depuis son dépôt public. La session reprise a retiré la
passation, puis l'installeur a recopié le moteur du socle, son verrou,
trois skills et les réglages de Claude Code, et régénéré la section du
socle d'`AGENTS.md`.

**La question.** Les fichiers que le socle protège (son moteur, ses
skills, son verrou, les réglages de Claude Code) ne changent qu'avec ton
approbation : celle-ci les couvre tous, et la pull request les montre
avant ta réponse.

Vingt-huit notes de version sont nouvelles, de 2026-12-05-a à
2026-12-07-p ; trois seulement demandent un geste. 2026-12-07-p :
l'installeur règle dans `.claude/settings.json` la fenêtre de compactage
automatique (le moment où Claude Code résume la conversation) à un
million de jetons pour six modèles, sans toucher au reste du fichier ;
chess ne réglait pas cette fenêtre lui-même. 2026-12-06-d : un prochain
jalon (un groupe de besoins du backlog) sans rien de prêt se signale ;
le prochain jalon de chess a une tâche prête, la tienne. 2026-12-05-d :
le plafond de la semaine d'une passation programmée se règle dans la
politique ; la politique reste telle quelle.

Les 38 fichiers : le verrou du moteur, 33 fichiers du moteur (code,
gabarits, aide et notes de version), trois skills (les lots, la
passation, la reprise après une limite) et les réglages de Claude Code.
La politique, l'adaptateur, les garde-fous (section de l'adoption
comprise), la CI du socle et `CODEOWNERS` ne changent pas.

## Éléments cités

- .claude/settings.json sha256:443e81d691c2ad78
- .claude/skills/socle-batch/SKILL.md sha256:eb36e6f5caed1641
- .claude/skills/socle-handoff/SKILL.md sha256:bfc61b661358b394
- .claude/skills/socle-resume/SKILL.md sha256:6a36493a0bb86cd8
- .socle/engine.lock sha256:44134e722e1c4821
- .socle/engine/socle/CHANGES.en.md sha256:8c6bb4700b1c310b
- .socle/engine/socle/CHANGES.md sha256:2bd290240a9a26fa
- .socle/engine/socle/FORMAT.md sha256:d0b65f7a80bbc1ab
- .socle/engine/socle/HELP.en.md sha256:ad293c5d73102ba7
- .socle/engine/socle/HELP.md sha256:0f9cd03784cf92e4
- .socle/engine/socle/archive.py sha256:53c842a3a77728a7
- .socle/engine/socle/checks_docs.py sha256:2ca60578bf4dd4ed
- .socle/engine/socle/checks_tests.py sha256:8266387dc9130290
- .socle/engine/socle/cli.py sha256:363daf7da9392888
- .socle/engine/socle/consumption.py sha256:d3253c5c9fa4c925
- .socle/engine/socle/handoff.py sha256:5ef4bd90be4e52bc
- .socle/engine/socle/hooks.py sha256:eb6f4763642134c7
- .socle/engine/socle/installer.py sha256:d35296a1700b2f0d
- .socle/engine/socle/language.py sha256:9ee1a21dab4e7f4c
- .socle/engine/socle/memory.py sha256:14d12a65c83ad7c1
- .socle/engine/socle/messages_en.py sha256:a8726bfd5477d7d7
- .socle/engine/socle/review.py sha256:bafe849ed5edc569
- .socle/engine/socle/roadmap.py sha256:d3b93c851d112e68
- .socle/engine/socle/selftest.py sha256:bf3e7a5ca8ca21c3
- .socle/engine/socle/state.py sha256:51282efd05fb659d
- .socle/engine/socle/templates/AGENTS.en.md sha256:fe5119308876212d
- .socle/engine/socle/templates/AGENTS.md sha256:36ee304002122f5b
- .socle/engine/socle/templates/handoff-steps.en.md sha256:2015970c7d9f479f
- .socle/engine/socle/templates/handoff-steps.md sha256:ee22fa052936ef57
- .socle/engine/socle/templates/policy.en.toml sha256:e707ee4ae9ca320a
- .socle/engine/socle/templates/policy.toml sha256:8ab3130e3d8fb845
- .socle/engine/socle/templates/settings.json sha256:ed71a93af6a87885
- .socle/engine/socle/templates/skills/socle-batch/SKILL.en.md sha256:b9d740fb257b3d14
- .socle/engine/socle/templates/skills/socle-batch/SKILL.md sha256:eb36e6f5caed1641
- .socle/engine/socle/templates/skills/socle-handoff/SKILL.en.md sha256:2fa0307b4606935e
- .socle/engine/socle/templates/skills/socle-handoff/SKILL.md sha256:bfc61b661358b394
- .socle/engine/socle/templates/skills/socle-resume/SKILL.en.md sha256:28dc2f9e826243ce
- .socle/engine/socle/templates/skills/socle-resume/SKILL.md sha256:6a36493a0bb86cd8

## Où regarder

- [Les notes de version du socle](https://github.com/theodubus/socle/blob/main/socle/CHANGES.md) :
  les vingt-huit notes, de 2026-12-05-a à 2026-12-07-p.
- La pull request de la mise à jour, dont le lien suit dans la
  conversation : le diff de chaque fichier, surtout celui de
  `.claude/settings.json`, qui n'ajoute que la fenêtre de compactage.

## Options

- **Valider** : les 38 fichiers sont approuvés, la CI du socle les admet,
  et tu fusionnes la pull request quand tu veux. Effort nul ; risque,
  celui d'une version du socle que tu as publiée ; réversible par une
  autre mise à jour.
- **Refuser** : la mise à jour ne se fusionne pas, et le dépôt reste au
  moteur du 30 nov. au soir. Réversible, la branche restant à relancer.

## Conséquences

Si tu valides : la CI de la pull request passe sur ces fichiers, et tu
la fusionnes. Si tu refuses : la pull request se ferme sans fusion.
Sans réponse : la pull request reste ouverte, et sa CI rouge sur ces
fichiers.

## Recommandation

Valider. Vérifié : les empreintes sont celles que `socle check` calcule
sur les fichiers posés par l'installeur, depuis la dernière version
publiée du dépôt public du socle, clonée le 8 déc. au matin ; la
politique, l'adaptateur et les garde-fous sont inchangés, leur empreinte
identique avant et après l'installeur. Supposé : que cette version du
socle est celle que tu voulais publier.

## Réponses possibles

- `valider` — les 38 fichiers sont approuvés ; tu fusionnes la pull request.
- `refuser` — la mise à jour ne se fusionne pas ; la pull request se ferme.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
