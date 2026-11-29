<!-- socle: couche=demandes zone=publique -->
# D-0037 — Approuver la mise à jour du socle du 29 nov. 2026 : ses 31 fichiers protégés

> date : 2026-11-29

## Décision demandée

Approuver les 31 fichiers protégés que pose la mise à jour du socle lancée
le 29 nov. 2026 sur ton prompt, tels que listés ci-dessous avec leur
empreinte.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust, avec son
interface, que tu développes avec un agent ; le socle est l'outil qui
tient sa mémoire, ses contrôles et ses hooks, installé le 11 nov. 2026
et mis à jour les 26 et 28 nov.

**Le chantier.** Le 28 nov., la mise à jour du socle de ce jour-là a été
fusionnée, puis une séance ordinaire a mené un lot et relevé ce que le
socle lui coûtait. Tu as tiré de ce relevé les corrections que porte une
version nouvelle, et tu as donné le 29 nov. un prompt de mise à jour ;
l'installeur a recopié le moteur du socle et ses skills depuis son dépôt
public, sans rien migrer d'autre.

**La question.** Les fichiers que le socle protège (son moteur, ses
skills, son verrou) ne changent qu'avec ton approbation : celle-ci les
couvre tous, et la pull request les montre avant ta réponse.

Les 31 fichiers : 27 du moteur, sous le dossier du moteur du socle,
gabarits des skills compris ; les skills du socle `socle-batch`,
`socle-handoff` et `socle-request` ; le verrou du moteur. Le skill
`socle-resume` ne change pas. La politique, l'adaptateur, les garde-fous
et la CI du socle ne changent pas. Le seul fichier non protégé que pose
l'installeur, la section du socle d'`AGENTS.md`, part dans la même pull
request, sans demande.

## Éléments cités

- .claude/skills/socle-batch/SKILL.md sha256:488183fa88e0f3eb
- .claude/skills/socle-handoff/SKILL.md sha256:5c97db355b65c548
- .claude/skills/socle-request/SKILL.md sha256:224ecb95f2f82be7
- .socle/engine.lock sha256:0c520bc373692307
- .socle/engine/socle/CHANGES.en.md sha256:caa01d5b31fb9bc2
- .socle/engine/socle/CHANGES.md sha256:a8f70673f9d7a76f
- .socle/engine/socle/FORMAT.md sha256:32136a2626075f5c
- .socle/engine/socle/HELP.en.md sha256:65ad60c355d3a6f0
- .socle/engine/socle/HELP.md sha256:47cc6249259b10d9
- .socle/engine/socle/adapters/python.toml sha256:a468c2d3b91e3257
- .socle/engine/socle/archive.py sha256:8c29f4219e18556f
- .socle/engine/socle/checks_memory.py sha256:e1cf264094b0fec6
- .socle/engine/socle/cli.py sha256:0251b01845ca8ce0
- .socle/engine/socle/config.py sha256:b1a9a29b1f28f41f
- .socle/engine/socle/handoff.py sha256:38ffa5d1d01079dc
- .socle/engine/socle/hooks.py sha256:37b0d3f11eaeb0aa
- .socle/engine/socle/language.py sha256:d3977f9369e1f974
- .socle/engine/socle/memory.py sha256:82f1587d09143aba
- .socle/engine/socle/messages_en.py sha256:a850073b93c25f3a
- .socle/engine/socle/roadmap.py sha256:65038c8a9d32c84d
- .socle/engine/socle/selftest.py sha256:88fb31950fdb59cc
- .socle/engine/socle/state.py sha256:0762be551054ad8c
- .socle/engine/socle/templates/AGENTS.en.md sha256:5b298d9c7f163f44
- .socle/engine/socle/templates/AGENTS.md sha256:6908a2ffc2cdb036
- .socle/engine/socle/templates/skills/socle-batch/SKILL.en.md sha256:50242b15e78834b0
- .socle/engine/socle/templates/skills/socle-batch/SKILL.md sha256:488183fa88e0f3eb
- .socle/engine/socle/templates/skills/socle-handoff/SKILL.en.md sha256:498c381bd3471554
- .socle/engine/socle/templates/skills/socle-handoff/SKILL.md sha256:5c97db355b65c548
- .socle/engine/socle/templates/skills/socle-request/SKILL.en.md sha256:5d93df075c16cfd6
- .socle/engine/socle/templates/skills/socle-request/SKILL.md sha256:224ecb95f2f82be7
- .socle/engine/socle/verification.py sha256:881be51c67b3e124

## Où regarder

- [Les notes de version du socle](https://github.com/theodubus/socle/blob/main/socle/CHANGES.md) :
  ce que chaque fichier change, note par note, de 2026-11-28-a à
  2026-11-29-f ; ton prompt du 29 nov. les regroupe par thème.
- La pull request de la mise à jour, dont le lien suit dans la
  conversation : le diff de chaque fichier, et la section du socle
  d'`AGENTS.md` régénérée.

## Options

- **Valider** : les 31 fichiers sont approuvés, la CI du socle les admet,
  et tu fusionnes la pull request quand tu veux. Effort nul ; risque,
  celui d'une version du socle que tu as publiée ; réversible par une
  autre mise à jour.
- **Refuser** : la mise à jour ne se fusionne pas, et le dépôt reste au
  moteur du 28 nov. Réversible, la branche restant à relancer.

## Conséquences

Si tu valides : la CI de la pull request passe sur ces fichiers, et tu
la fusionnes. Si tu refuses : la pull request se ferme sans fusion.
Sans réponse : la pull request reste ouverte, et sa CI rouge sur ces
fichiers.

## Recommandation

Valider. Vérifié : les empreintes sont celles que `socle check` calcule
sur les fichiers posés par l'installeur, depuis la dernière version
publiée du dépôt public du socle, clonée le 29 nov. ; la politique,
l'adaptateur et les garde-fous sont inchangés, comparés octet par octet à
leur copie d'avant l'installeur. Supposé : que cette version du socle est
celle que tu voulais publier.

## Réponses possibles

- `valider` — les 31 fichiers sont approuvés ; tu fusionnes la pull request.
- `refuser` — la mise à jour ne se fusionne pas ; la pull request se ferme.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
