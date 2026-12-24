<!-- socle: couche=demandes zone=publique -->
# D-0109 — Approuver les fichiers protégés que pose la mise à jour du socle 0.3.0 vers 0.3.3, des notes 2026-12-22-k à 2026-12-23-p

> date : 2026-12-24

## Décision demandée

Approuver les 66 fichiers protégés que pose la mise à jour du socle lancée le 24 déc. 2026 vers 10 h 12, heure de Paris, tels que listés ci-dessous avec leur empreinte.

## Contexte

**Le projet.** chess, alias ShallowRed, est ton moteur d'échecs en Rust qui parle UCI, avec son interface ; le socle est l'outillage qui tient sa mémoire, ses hooks et ses contrôles, installé le 11 nov. 2026 et mis à jour plusieurs fois depuis, la dernière le 22 déc. au soir.

**Le chantier.** Dans la nuit du 23 au 24 déc., tu as demandé que la session suivante mette le socle à jour et ne fasse rien d'autre, et tu l'as lancée le 24 déc. vers 10 h 09. L'installeur a recopié le moteur du socle, son verrou, sa CI, deux skills et un réglage de Claude Code, et retiré un skill ; il reste ton accord, puis la fusion. Les matchs en cours sur les runners n'en dépendent pas.

**La question.** Les fichiers que le socle protège (son moteur, ses skills, son verrou, sa CI, les réglages de Claude Code) ne changent qu'avec ton approbation : celle-ci les couvre tous, et la pull request de la branche les montre avant ta réponse.

Dix-neuf notes de version sont nouvelles, de 2026-12-22-k à 2026-12-23-p. Aucune ne demande de geste.

Les deux changements qui touchent à ce que l'agent peut faire seul :

- les réglages de Claude Code autorisent d'avance une commande, et une seule : celle par laquelle l'agent fusionne une pull request de `theodubus/chess`. Tu lui avais déjà permis de fusionner ses pull requests à CI verte ; seul Claude Code pouvait encore s'arrêter pour te le redemander. Le hook du socle juge toujours la pull request avant ;
- l'agent peut aussi armer la fusion automatique de GitHub sur sa pull request : GitHub la fusionne alors lui-même quand les contrôles exigés sont verts. Le hook refuse si la tête de la pull request n'est pas le dernier commit que l'agent a poussé.

Ce qui change d'autre à l'usage :

- la CI du socle annule les exécutions d'un push quand un plus récent arrive sur la même branche, jamais sur `main` ; et l'auto-test du socle, quatre minutes, ne se rejoue plus qu'à une mise à jour du socle et sur `main` ;
- le hook avant envoi rejoue les tests d'un correctif avant qu'il parte, trois minutes au plus, au lieu de laisser la CI le refuser une fois poussé ;
- la mémoire privée, que chess n'a jamais employée, est retirée du socle, avec son skill et ses commandes ;
- la session qui a passé la main s'archive dans plus de cas, une reprise n'est plus refusée à cause des commits de la session d'avant, et l'état donne la vraie dernière entrée du journal les jours de plus de vingt-six entrées ;
- un projet privé peut faire tourner sa CI dans une copie publique de son code ; chess, déjà public, n'en déclare pas.

Les 66 fichiers : le verrou, les réglages de Claude Code, la CI du socle, trois skills (la passation et la mise à jour changés, la mémoire privée supprimée) et 60 fichiers du moteur (code, gabarits, aide et notes de version), dont quatre supprimés avec la mémoire privée et cinq neufs pour la copie publique. La politique, l'adaptateur, les garde-fous et `CODEOWNERS` ne changent pas ; la section du socle d'`AGENTS.md` perd ce qu'elle disait de la mémoire privée. Le garde-fou `[direction_review] every_batches`, le nombre de lots entre deux revues de cap, reste non déclaré, à 5 par défaut, comme aux mises à jour d'avant.

## Éléments cités

- `.claude/settings.json` sha256:3be5bb26e498f4b2
- `.claude/skills/socle-handoff/SKILL.md` sha256:47a12a8bf74902a6
- `.claude/skills/socle-private-memory/SKILL.md` supprimé
- `.claude/skills/socle-update/SKILL.md` sha256:0c4dc5fbf9ec16d1
- `.github/workflows/socle.yml` sha256:aa6cf550889485ab
- `.socle/engine.lock` sha256:c643193fd2e1e647
- `.socle/engine/socle/CHANGES.en.md` sha256:c2c5e3bb25309c0c
- `.socle/engine/socle/CHANGES.md` sha256:2cd5613df0541f27
- `.socle/engine/socle/FORMAT.md` sha256:ae76d22609e87526
- `.socle/engine/socle/HELP.en.md` sha256:4cb9a95537c7abbe
- `.socle/engine/socle/HELP.md` sha256:119c83a18b76d1dc
- `.socle/engine/socle/__init__.py` sha256:8e797e821f47d914
- `.socle/engine/socle/adapters/README.md` sha256:d71be4bbebfb9704
- `.socle/engine/socle/archive.py` sha256:2e01fa6c2ebbdda2
- `.socle/engine/socle/checks_docs.py` sha256:984f482277d5eb87
- `.socle/engine/socle/checks_memory.py` sha256:759ed484193c3458
- `.socle/engine/socle/checks_ratchet.py` sha256:6596886a7bfed7cc
- `.socle/engine/socle/checks_tests.py` sha256:231eb51f5777b4f8
- `.socle/engine/socle/cli.py` sha256:e39d9e344af41766
- `.socle/engine/socle/config.py` sha256:8ceefae3a8a015b2
- `.socle/engine/socle/context.py` sha256:6a7749aa46d38970
- `.socle/engine/socle/direction.py` sha256:31b2158188abf3a6
- `.socle/engine/socle/fingerprint.py` sha256:41cd824ccd22116a
- `.socle/engine/socle/handoff.py` sha256:800f66ad0d25e2f3
- `.socle/engine/socle/hooks.py` sha256:7b5a2624551448e6
- `.socle/engine/socle/identifiers.py` sha256:e6b150d28ed408c4
- `.socle/engine/socle/initialization.py` sha256:e7fa92446274fcd0
- `.socle/engine/socle/installer.py` sha256:364f8e703d268eaf
- `.socle/engine/socle/language.py` sha256:009abb572313eae2
- `.socle/engine/socle/links.py` sha256:b39d16dcc70af9bb
- `.socle/engine/socle/memory.py` sha256:07c8668eab48a560
- `.socle/engine/socle/messages_en.py` sha256:bf1da0c4e5741903
- `.socle/engine/socle/migration.py` sha256:b55a722361a39881
- `.socle/engine/socle/move.py` supprimé
- `.socle/engine/socle/mutation.py` sha256:c79d04998e3b1c27
- `.socle/engine/socle/private.py` sha256:116ab6955849de50
- `.socle/engine/socle/private_setup.py` supprimé
- `.socle/engine/socle/public_copy.py` sha256:3b813a1995ec6fe8
- `.socle/engine/socle/readings.py` sha256:ffc87417c2d124ef
- `.socle/engine/socle/requests.py` sha256:63156dcced7a2a6b
- `.socle/engine/socle/review.py` sha256:e8bee275cb6a32e2
- `.socle/engine/socle/selftest.py` sha256:5f2f87976e4fc6e2
- `.socle/engine/socle/sessions.py` sha256:119b824b937b1b31
- `.socle/engine/socle/state.py` sha256:0b2cf842b668384d
- `.socle/engine/socle/templates/AGENTS.en.md` sha256:9d88c9658e464aa9
- `.socle/engine/socle/templates/AGENTS.md` sha256:73bbd83d129d2418
- `.socle/engine/socle/templates/guardrails.en.toml` sha256:f3e12d6f8e2797a9
- `.socle/engine/socle/templates/guardrails.toml` sha256:afe2daf5ad759b01
- `.socle/engine/socle/templates/handoff-steps.en.md` sha256:d1be0b8753cfba27
- `.socle/engine/socle/templates/handoff-steps.md` sha256:0171af7fdec815a8
- `.socle/engine/socle/templates/policy.en.toml` sha256:880dbdc89ace186e
- `.socle/engine/socle/templates/policy.toml` sha256:db6250f637ef6dd7
- `.socle/engine/socle/templates/skills/socle-handoff/SKILL.en.md` sha256:163cc8e1a48bfe26
- `.socle/engine/socle/templates/skills/socle-handoff/SKILL.md` sha256:47a12a8bf74902a6
- `.socle/engine/socle/templates/skills/socle-private-memory/SKILL.en.md` supprimé
- `.socle/engine/socle/templates/skills/socle-private-memory/SKILL.md` supprimé
- `.socle/engine/socle/templates/skills/socle-update/SKILL.en.md` sha256:afa4168855a7be0b
- `.socle/engine/socle/templates/skills/socle-update/SKILL.md` sha256:0c4dc5fbf9ec16d1
- `.socle/engine/socle/templates/socle-copy.en.yml` sha256:3d7da0a740ee9fa0
- `.socle/engine/socle/templates/socle-copy.yml` sha256:a56c1d23e524daf6
- `.socle/engine/socle/templates/socle-with-copy.en.yml` sha256:c17c111b4f12f1a4
- `.socle/engine/socle/templates/socle-with-copy.yml` sha256:9266ada950c9b6b7
- `.socle/engine/socle/templates/socle.en.yml` sha256:f3b7a3f3e1a0fdfe
- `.socle/engine/socle/templates/socle.yml` sha256:6ee25e634804d5f5
- `.socle/engine/socle/tests_reader.py` sha256:76feea2f0cce4cd2
- `.socle/engine/socle/utils.py` sha256:3ae185df3a30ee96

## Où regarder

- [Les notes de version du socle](https://github.com/theodubus/socle/blob/aea4a41/socle/CHANGES.md) : les dix-neuf notes, de 2026-12-22-k à 2026-12-23-p, en tête du fichier ; 2026-12-22-k et 2026-12-23-j disent ce qui change pour la fusion.
- [Le diff de la branche](https://github.com/theodubus/chess/compare/main...claude/charming-dijkstra-l6yhrj) : chaque fichier, tel qu'il entrerait.

## Options

- **Valider** : les 66 fichiers sont approuvés, la CI du socle les admet, et l'agent fusionne la pull request à CI verte. Effort nul ; risque, celui d'une version du socle que tu as publiée ; réversible par une autre mise à jour.
- **Refuser** : ces fichiers sortent de la branche, et chess garde le socle 0.3.0. Effort nul, aucun risque ; réversible, la mise à jour restant à relancer.

## Conséquences

Si tu valides : l'agent fusionne la pull request à CI verte par un commit de fusion, et la session suivante reprend les travaux, en commençant par le verdict du premier match mesuré en deux temps. Si tu refuses : les fichiers sortent de la branche, et les travaux reprennent sur le socle 0.3.0. Sans réponse : la pull request reste ouverte et rouge sur le seul contrôle `protege.fichiers`, et les matchs continuent.

## Recommandation

Valider. Vérifié : l'installeur a gardé la politique, l'adaptateur et les garde-fous du projet ; son audit passe tous les contrôles du socle, sauf `protege.fichiers`, qui attend cette réponse ; le format, clippy et les tests du projet passent sur l'arbre mis à jour. Supposé : que les notes de version disent tout ce que changent ces fichiers, que l'agent a parcourus sans les relire ligne à ligne.

## Réponses possibles

- `valider` — les 66 fichiers sont approuvés ; l'agent fusionne la pull request à CI verte.
- `refuser` — les fichiers protégés sortent de la branche ; chess garde le socle 0.3.0.
- `contexte-insuffisant` — la demande revient à l'agent, qui la réécrit en une demande qui la remplace.
