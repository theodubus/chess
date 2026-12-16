<!-- socle: couche=demandes zone=publique -->
# D-0082 — Approuver les fichiers protégés que pose la mise à jour du socle 0.2.0, des notes 2026-12-07-p à 2026-12-15-e

> date : 2026-12-16

## Décision demandée

Approuver les 41 fichiers protégés que pose la mise à jour du socle
lancée le 16 déc. 2026 au matin sur ton prompt, tels que listés
ci-dessous avec leur empreinte.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust, avec son
interface, que tu développes avec un agent ; le socle est l'outil qui
tient sa mémoire, ses contrôles et ses hooks, installé le 11 nov. 2026
et mis à jour plusieurs fois depuis, la dernière le 8 déc.

**Le chantier.** La génération de données d'entraînement du réseau (sa
troisième vague de seize jobs) tourne sur les runners depuis ce matin ;
tu as demandé, le 16 déc. vers 10 h 35, qu'une session parte aussitôt
mettre à jour le socle depuis son dépôt public, avant la relève de cette
vague. L'installeur a recopié le moteur du socle, son verrou, cinq
skills, dont un nouveau (`socle-update`, la mise à jour elle-même), et
les réglages de Claude Code, et régénéré la section du socle
d'`AGENTS.md`.

**La question.** Les fichiers que le socle protège (son moteur, ses
skills, son verrou, les réglages de Claude Code) ne changent qu'avec ton
approbation : celle-ci les couvre tous, et la pull request les montre
avant ta réponse.

Seize notes de version sont nouvelles, de 2026-12-14-a à 2026-12-15-e ;
deux seulement demandent un geste, fait dans la même pull request, hors
de ces fichiers. 2026-12-14-h : le nom d'une session cloud se calcule
(statut, heure de départ, dépôt, lot, sujet), à l'heure du fuseau que
déclarent les garde-fous ; leur section `[sessions]` reçoit
`timezone = "Europe/Paris"`, un réglage libre, une fois le moteur
commité. 2026-12-14-b : un besoin destiné à toi qui ne demanderait que
de supprimer une branche déjà donnée par l'état se clôt ; aucun n'est
ouvert. Trois notes, 2026-12-14-h, -i et -j, couvrent les consignes que
tu m'avais données en attendant le socle, sur le nom des sessions, le
compte rendu à la session créatrice et « Pour toi » : une demande à part
te propose de les lever.

Les 41 fichiers : le verrou du moteur, 34 fichiers du moteur (code, dont
un module neuf pour le nom des sessions, gabarits, aide et notes de
version), cinq skills (les lots, la passation, les demandes, la reprise
après une limite, la mise à jour) et les réglages de Claude Code, dont
le seul changement est l'ordre des deux hooks qui précèdent un appel
d'outil : celui de chess sur les attentes au premier plan passe avant
celui du socle, et aucun des deux ne change. La politique, l'adaptateur,
les garde-fous, la CI du socle et `CODEOWNERS` ne changent pas.

## Éléments cités

- `.claude/settings.json` sha256:501f093a910363ab
- `.claude/skills/socle-batch/SKILL.md` sha256:d338191916c19ab8
- `.claude/skills/socle-handoff/SKILL.md` sha256:65931c31cc316e82
- `.claude/skills/socle-request/SKILL.md` sha256:b8ad465c8f8c3801
- `.claude/skills/socle-resume/SKILL.md` sha256:efa032342b1a6d9b
- `.claude/skills/socle-update/SKILL.md` sha256:2b0e05998029d5d6
- `.socle/engine.lock` sha256:2ffb96db4ee35d23
- `.socle/engine/socle/CHANGES.en.md` sha256:b1987e588ca27bd2
- `.socle/engine/socle/CHANGES.md` sha256:a572e63e4bef5b3b
- `.socle/engine/socle/HELP.en.md` sha256:1b4629a763f6817f
- `.socle/engine/socle/HELP.md` sha256:d6bd899470e8f1c6
- `.socle/engine/socle/branches.py` sha256:33412c2276b6507c
- `.socle/engine/socle/checks_memory.py` sha256:fbbf2985b521bbc9
- `.socle/engine/socle/checks_ratchet.py` sha256:eb245aa2ba4a0543
- `.socle/engine/socle/cli.py` sha256:072ccc583ae04827
- `.socle/engine/socle/consumption.py` sha256:3666d71ee29b14f0
- `.socle/engine/socle/handoff.py` sha256:ce35072dcebc0a86
- `.socle/engine/socle/hooks.py` sha256:cf27062654d5c975
- `.socle/engine/socle/human.py` sha256:28c9c666e85eec8b
- `.socle/engine/socle/installer.py` sha256:6912f659ca3d65fb
- `.socle/engine/socle/messages_en.py` sha256:ba85d84387d36d60
- `.socle/engine/socle/selftest.py` sha256:e455372d8cb52cc2
- `.socle/engine/socle/sessions.py` sha256:d4bf8b118a5d7931
- `.socle/engine/socle/state.py` sha256:2fc0d0573c900ab9
- `.socle/engine/socle/templates/AGENTS.en.md` sha256:6b354adb8732b44f
- `.socle/engine/socle/templates/AGENTS.md` sha256:5ce17d8a22905acb
- `.socle/engine/socle/templates/guardrails.en.toml` sha256:aae1e652e46e54ab
- `.socle/engine/socle/templates/guardrails.toml` sha256:19190d71c595ff58
- `.socle/engine/socle/templates/handoff-steps.en.md` sha256:14c85f79f1c9ab68
- `.socle/engine/socle/templates/handoff-steps.md` sha256:66c60069d8954371
- `.socle/engine/socle/templates/skills/socle-batch/SKILL.en.md` sha256:f1e365c8905579bf
- `.socle/engine/socle/templates/skills/socle-batch/SKILL.md` sha256:d338191916c19ab8
- `.socle/engine/socle/templates/skills/socle-handoff/SKILL.en.md` sha256:b6ac1497cbc07bdb
- `.socle/engine/socle/templates/skills/socle-handoff/SKILL.md` sha256:65931c31cc316e82
- `.socle/engine/socle/templates/skills/socle-request/SKILL.en.md` sha256:d6b666fc57407a7b
- `.socle/engine/socle/templates/skills/socle-request/SKILL.md` sha256:b8ad465c8f8c3801
- `.socle/engine/socle/templates/skills/socle-resume/SKILL.en.md` sha256:af2e278c659b9f86
- `.socle/engine/socle/templates/skills/socle-resume/SKILL.md` sha256:efa032342b1a6d9b
- `.socle/engine/socle/templates/skills/socle-update/SKILL.en.md` sha256:bedf7418c502c354
- `.socle/engine/socle/templates/skills/socle-update/SKILL.md` sha256:2b0e05998029d5d6
- `.socle/engine/socle/verification.py` sha256:1f76035a16cffb4d

## Où regarder

- [Les notes de version du socle](https://github.com/theodubus/socle/blob/main/socle/CHANGES.md) :
  les seize notes, de 2026-12-14-a à 2026-12-15-e, en tête du fichier.
- La pull request de la mise à jour, dont le lien suit dans la
  conversation : le diff de chaque fichier, surtout celui de
  `.claude/settings.json`, qui ne fait qu'échanger l'ordre de deux hooks.

## Options

- **Valider** : les 41 fichiers sont approuvés, la CI du socle les admet,
  et tu fusionnes la pull request quand tu veux. Effort nul ; risque,
  celui d'une version du socle que tu as publiée ; réversible par une
  autre mise à jour.
- **Refuser** : la mise à jour ne se fusionne pas, et le dépôt reste au
  moteur du 8 déc. Réversible, la mise à jour restant à relancer.

## Conséquences

Si tu valides : la CI de la pull request passe sur ces fichiers, et tu
la fusionnes. Si tu refuses : ces fichiers sortent de la pull request,
qui garde le reste du travail de la branche. Sans réponse : la pull
request reste ouverte, sa CI rouge sur ces fichiers.

## Recommandation

Valider. Vérifié : les empreintes sont celles que `socle check` calcule
sur les fichiers posés par l'installeur, depuis la dernière version
publiée du dépôt public du socle, clonée le 16 déc. au matin, et la
liste ci-dessus est identique, ligne pour ligne, à celle de l'audit de
l'installeur ; la politique, l'adaptateur et les garde-fous ne changent
pas à l'installeur. Supposé : que cette version du socle est celle que
tu voulais publier.

## Réponses possibles

- `valider` — les 41 fichiers sont approuvés ; tu fusionnes la pull request.
- `refuser` — la mise à jour ne se fusionne pas ; ses fichiers sortent de la pull request.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
