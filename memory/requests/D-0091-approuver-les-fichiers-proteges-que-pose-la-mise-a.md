<!-- socle: couche=demandes zone=publique -->
# D-0091 — Approuver les fichiers protégés que pose la mise à jour du socle 0.2.0, des notes 2026-12-15-e à 2026-12-21-d

> date : 2026-12-21

## Décision demandée

Approuver les 47 fichiers protégés que pose la mise à jour du socle
lancée le 21 déc. 2026 après-midi, tels que listés ci-dessous avec leur
empreinte.

## Contexte

**Le projet.** ShallowRed est un moteur d'échecs en Rust, avec son
interface, que tu développes avec un agent ; le socle est l'outil qui
tient sa mémoire, ses contrôles et ses hooks, installé le 11 nov. 2026
et mis à jour plusieurs fois depuis, la dernière le 16 déc.

**Le chantier.** Le match du réseau candidat n10r16h512e contre le
réseau qui joue tourne sur les runners jusque vers 20 h ; tu as demandé
le 21 déc. vers 14 h 20 qu'une session mette d'abord le socle à jour, la
mise à jour étant prête. La pull request du relevé de ce réseau a été
fusionnée à 14 h 38 ; l'installeur a ensuite recopié le moteur du
socle, son verrou et cinq skills, dont un nouveau, la revue de cap, et
régénéré la section du socle d'`AGENTS.md`.

**La question.** Les fichiers que le socle protège (son moteur, ses
skills, son verrou) ne changent qu'avec ton approbation : celle-ci les
couvre tous, et la pull request les montre avant ta réponse.

Vingt-sept notes de version sont nouvelles, de 2026-12-16-a à
2026-12-21-d. Une seule demande un geste, 2026-12-20-h, la revue de
cap : tous les cinq lots clos, un relecteur sans contexte juge si
l'effort va vers le but du projet. chess n'en ayant tenu aucune, l'état
la dit due dès maintenant ; tu as demandé que celle-ci attende ta
validation, ce que tient un besoin bloqué, hors de cette demande. Les
autres corrigent pour la plupart les constats de chess transmis le
16 déc. : la feuille de route collée sans coupure, deux jalons au même
rang qui ne demandent plus leur ordre, l'attente au premier plan
refusée par le hook, l'heure de départ d'une passation, la chaîne
après un message relayé, l'archivage des sessions d'une reprise
demandée par toi, la fusion par la session qui reprend, la borne de la
lignée de la plateforme, les liens qui ne relancent plus le tour.

Les 47 fichiers : le verrou, 41 fichiers du moteur (code, dont un
module neuf pour la revue de cap, gabarits, aide et notes de version)
et cinq skills (les lots, la revue de cap, la passation, les demandes,
la mise à jour). Les réglages de Claude Code, la politique,
l'adaptateur, les garde-fous, la CI du socle et `CODEOWNERS` ne
changent pas. L'installeur signale deux réglages nouveaux que ta
politique n'a pas, à toi seul : `prune_branches` et `[handoff]
week_ceiling` ; et un des garde-fous, `[direction_review]
every_batches`, non déclaré, qui vaut 5 par défaut.

## Éléments cités

- `.claude/skills/socle-batch/SKILL.md` sha256:5b8a0f85e16dfe94
- `.claude/skills/socle-direction-review/SKILL.md` sha256:2331440bd2566078
- `.claude/skills/socle-handoff/SKILL.md` sha256:3d701aee67ad3340
- `.claude/skills/socle-request/SKILL.md` sha256:540168c2a3ba7589
- `.claude/skills/socle-update/SKILL.md` sha256:4bcb4befbbb2ee70
- `.socle/engine.lock` sha256:de335e2fd9cb51e0
- `.socle/engine/socle/CHANGES.en.md` sha256:b53b88d6f2a7c596
- `.socle/engine/socle/CHANGES.md` sha256:9ccc713364e044b3
- `.socle/engine/socle/FORMAT.md` sha256:d0a86ef2ebb519ff
- `.socle/engine/socle/HELP.en.md` sha256:da167d2f69cb7036
- `.socle/engine/socle/HELP.md` sha256:d61a7ae9369ad0fe
- `.socle/engine/socle/adapters/README.md` sha256:491f00509bb7df3d
- `.socle/engine/socle/checks_ratchet.py` sha256:c7f5740ea648d7b5
- `.socle/engine/socle/cli.py` sha256:cc8bbccdc287e48b
- `.socle/engine/socle/config.py` sha256:276b67027dc05aa7
- `.socle/engine/socle/direction.py` sha256:ddf7f496835a9a61
- `.socle/engine/socle/handoff.py` sha256:86020dc0c8038975
- `.socle/engine/socle/hooks.py` sha256:164c256dbd777f04
- `.socle/engine/socle/human.py` sha256:eb429415ca128362
- `.socle/engine/socle/language.py` sha256:8f79256fec95a5df
- `.socle/engine/socle/links.py` sha256:9da081095aaed1b2
- `.socle/engine/socle/memory.py` sha256:be33500a291dc960
- `.socle/engine/socle/messages_en.py` sha256:34b63042445715ec
- `.socle/engine/socle/requests.py` sha256:219ba72a01cd9daa
- `.socle/engine/socle/roadmap.py` sha256:2c5c6858980be25d
- `.socle/engine/socle/selftest.py` sha256:bf60907bb5fab49b
- `.socle/engine/socle/sessions.py` sha256:fa3521a754b98327
- `.socle/engine/socle/state.py` sha256:4dc4797987517455
- `.socle/engine/socle/templates/AGENTS.en.md` sha256:47790d82c0a51ddc
- `.socle/engine/socle/templates/AGENTS.md` sha256:36c6e8305e7a65b0
- `.socle/engine/socle/templates/guardrails.en.toml` sha256:d5d83b97fac2eb96
- `.socle/engine/socle/templates/guardrails.toml` sha256:31591e6e0b5bbe01
- `.socle/engine/socle/templates/handoff-steps.en.md` sha256:8891d84b56971e74
- `.socle/engine/socle/templates/handoff-steps.md` sha256:29b6516a08d7c7c5
- `.socle/engine/socle/templates/policy.en.toml` sha256:a1b5bfbe6c6267a0
- `.socle/engine/socle/templates/policy.toml` sha256:1a4829594e29590e
- `.socle/engine/socle/templates/skills/socle-batch/SKILL.en.md` sha256:194ce4f548468c1f
- `.socle/engine/socle/templates/skills/socle-batch/SKILL.md` sha256:5b8a0f85e16dfe94
- `.socle/engine/socle/templates/skills/socle-direction-review/SKILL.en.md` sha256:f05bbb020491bab2
- `.socle/engine/socle/templates/skills/socle-direction-review/SKILL.md` sha256:2331440bd2566078
- `.socle/engine/socle/templates/skills/socle-handoff/SKILL.en.md` sha256:7a38ecba90d97929
- `.socle/engine/socle/templates/skills/socle-handoff/SKILL.md` sha256:3d701aee67ad3340
- `.socle/engine/socle/templates/skills/socle-request/SKILL.en.md` sha256:9a2de94da7b9bb0b
- `.socle/engine/socle/templates/skills/socle-request/SKILL.md` sha256:540168c2a3ba7589
- `.socle/engine/socle/templates/skills/socle-update/SKILL.en.md` sha256:e20b419fdb91f2fc
- `.socle/engine/socle/templates/skills/socle-update/SKILL.md` sha256:4bcb4befbbb2ee70
- `.socle/engine/socle/utils.py` sha256:e410b25cc101bda1

## Où regarder

- [Les notes de version du socle](https://github.com/theodubus/socle/blob/main/socle/CHANGES.md) :
  les vingt-sept notes, de 2026-12-16-a à 2026-12-21-d, en tête du
  fichier ; seule 2026-12-20-h demande un geste.
- La pull request de la mise à jour, dont le lien suit dans la
  conversation : le diff de chaque fichier.

## Options

- **Valider** : les 47 fichiers sont approuvés, la CI du socle les
  admet, et l'agent fusionne la pull request à CI verte. Effort nul ;
  risque, celui d'une version du socle que tu as publiée ; réversible
  par une autre mise à jour.
- **Refuser** : la mise à jour ne se fusionne pas, et le dépôt reste au
  moteur du 16 déc. Réversible, la mise à jour restant à relancer.

## Conséquences

Si tu valides : la CI de la pull request passe sur ces fichiers, et
l'agent la fusionne. Si tu refuses : ces fichiers sortent de la pull
request, qui garde le reste du travail de la branche. Sans réponse : la
pull request reste ouverte et rouge sur `protege.fichiers`, et le
travail suivant (le verdict du match, vers 20 h) s'y ajoute.

## Recommandation

Valider. Vérifié : l'installeur a gardé la politique, l'adaptateur et
les garde-fous du projet ; l'état s'imprime sans coupure ; `socle
verify --fast` passe toutes les étapes de l'adaptateur (format, lint,
tests, auto-tests des outils) sur l'arbre mis à jour, le seul contrôle
en échec étant `protege.fichiers`, qui attend cette réponse. Supposé :
que les notes de version disent tout ce que changent ces fichiers.

## Réponses possibles

- `valider` — les 47 fichiers sont approuvés ; l'agent fusionne la pull request à CI verte.
- `refuser` — les fichiers protégés sortent de la pull request, le socle reste au moteur du 16 déc.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
