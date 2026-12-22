<!-- socle: couche=demandes zone=publique -->
# D-0098 — Approuver les fichiers protégés que pose la mise à jour du socle 0.2.0, des notes 2026-12-21-e à 2026-12-21-n

> date : 2026-12-21

## Décision demandée

Approuver les 21 fichiers protégés que pose la mise à jour du socle lancée le 22 déc. 2026 vers 0 h 45, heure de Paris, tels que listés ci-dessous avec leur empreinte.

## Contexte

**Le projet.** chess, alias ShallowRed, est ton moteur d'échecs en Rust qui parle UCI, avec son interface ; le socle est l'outillage qui tient sa mémoire, ses hooks et ses contrôles, installé le 11 nov. 2026 et mis à jour plusieurs fois depuis, la dernière le 21 déc. après-midi.

**Le chantier.** La pull request #423 porte le nouveau réseau n10r16h512e et le correctif du pat dans la quiescence ; le contrôle `tests.regression` du socle la refusait à tort, et tu as transmis ce constat au socle le 21 déc. au soir. Le 22 déc. vers 0 h 30, tu as écrit que la mise à jour était prête et demandé qu'une session la fasse tout de suite, pour débloquer #423.

**La question.** Les fichiers que le socle protège (son moteur, ses skills, son verrou, les réglages de Claude Code) ne changent qu'avec ton approbation : celle-ci les couvre tous, et la pull request #423 les montre avant ta réponse.

Dix notes de version sont nouvelles, de 2026-12-21-e à 2026-12-21-n. **2026-12-21-n corrige le faux refus** : en Rust, un `#[cfg(test)]` posé sur un champ de structure faisait lire tout le bloc suivant, ici `impl Search`, comme un module de tests ; l'attribut ne couvre plus que ce qu'il marque. Deux notes demandent un geste. **2026-12-21-l** : les réglages de Claude Code gagnent la fenêtre de compactage d'un million de jetons pour Opus 5.6, Sonnet 5.6 et tout modèle à venir ; c'est le seul fichier protégé hors du moteur et des skills. **2026-12-21-g** : l'état prévient quand la prochaine entrée d'une couche ferait déborder son budget ; il le dit déjà de la mémoire canonique, à 19 988 octets sur 20 000, et l'agent archivera au journal des faits qui ne servent plus avant d'en écrire un, sans toucher au budget. Les autres notes corrigent la passation, la revue de cap et les demandes.

Les 21 fichiers : le verrou, les réglages de Claude Code, deux skills (la passation, les demandes) et 17 fichiers du moteur (code, gabarits, aide et notes de version). La politique, l'adaptateur, les garde-fous, la CI du socle, `CODEOWNERS` et la section du socle d'`AGENTS.md` ne changent pas. Le garde-fou `[direction_review] every_batches` reste non déclaré, à 5 par défaut, comme à la mise à jour d'avant.

## Éléments cités

- `.claude/settings.json` sha256:2e8bcda952ce4fc4
- `.claude/skills/socle-handoff/SKILL.md` sha256:d55780836cceae44
- `.claude/skills/socle-request/SKILL.md` sha256:8ab3177dcaa1b642
- `.socle/engine.lock` sha256:9289105124288424
- `.socle/engine/socle/CHANGES.en.md` sha256:0a51760326c59165
- `.socle/engine/socle/CHANGES.md` sha256:a3aa555edaad2d28
- `.socle/engine/socle/HELP.en.md` sha256:bdf81d758f66daba
- `.socle/engine/socle/HELP.md` sha256:204c7f7a5ed183b6
- `.socle/engine/socle/adapters/README.md` sha256:ad64f9881e76bed3
- `.socle/engine/socle/cli.py` sha256:4f0a49969d27907c
- `.socle/engine/socle/direction.py` sha256:fae27fdb0d5e6bc9
- `.socle/engine/socle/handoff.py` sha256:24d31a8c50bcbf48
- `.socle/engine/socle/installer.py` sha256:e31fabccdee61260
- `.socle/engine/socle/messages_en.py` sha256:f9142c67b7828efc
- `.socle/engine/socle/state.py` sha256:3d0128c2ea0d4be8
- `.socle/engine/socle/templates/settings.json` sha256:00fbc70d2b18f8f9
- `.socle/engine/socle/templates/skills/socle-handoff/SKILL.en.md` sha256:8227e9c44dfdf309
- `.socle/engine/socle/templates/skills/socle-handoff/SKILL.md` sha256:d55780836cceae44
- `.socle/engine/socle/templates/skills/socle-request/SKILL.en.md` sha256:32dc48a2bcc65858
- `.socle/engine/socle/templates/skills/socle-request/SKILL.md` sha256:8ab3177dcaa1b642
- `.socle/engine/socle/tests_reader.py` sha256:bdc0c9693e4ae135
- J-2026-12-21-AP@90eebab8 — l'entrée du journal qui consigne ta demande de lancer la mise à jour tout de suite.
- D-0097@3db95f28 — la demande en attente sur la façon de faire entrer #423, que cette mise à jour rend sans objet si le refus tombe.

## Où regarder

- [Les notes de version du socle](https://github.com/theodubus/socle/blob/343809c/socle/CHANGES.md) : les dix notes, de 2026-12-21-e à 2026-12-21-n, en tête du fichier ; 2026-12-21-l et 2026-12-21-g demandent un geste.
- [#423](https://github.com/theodubus/chess/pull/423) : le diff de chaque fichier, et la CI, où `tests.regression` doit passer.

## Options

- **Valider** : les 21 fichiers sont approuvés, la CI du socle les admet, et l'agent fusionne #423 à CI verte. Effort nul ; risque, celui d'une version du socle que tu as publiée ; réversible par une autre mise à jour.
- **Refuser** : ces fichiers sortent de #423, qui reste bloquée par le faux refus ; D-0097 reprend alors son objet. Réversible, la mise à jour restant à relancer.

## Conséquences

Si tu valides : la CI de #423 passe sur ces fichiers, et l'agent la fusionne par un commit de fusion, puis relève le balayage de mutation. Si tu refuses : les fichiers sortent de #423, toujours bloquée. Sans réponse : #423 reste ouverte et rouge sur `protege.fichiers`, et le verdict du match en cours, vers 3 h 20, s'y ajoute.

## Recommandation

Valider. Vérifié : l'installeur a gardé la politique, l'adaptateur et les garde-fous du projet ; l'état s'imprime sans coupure ; `socle verify --fast` passe toutes les étapes de l'adaptateur (format, lint, tests, auto-tests des outils) sur l'arbre mis à jour, le seul contrôle en échec étant `protege.fichiers`, qui attend cette réponse. Supposé : que les notes de version disent tout ce que changent ces fichiers.

## Réponses possibles

- `valider` — les 21 fichiers sont approuvés ; l'agent fusionne #423 à CI verte.
- `refuser` — les fichiers protégés sortent de #423, qui reste bloquée ; le socle reste à la version du 21 déc. après-midi.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
