<!-- socle: couche=backlog zone=publique -->
# T-0065 — Déclarer le hook d'attente dans .claude/settings.json et l'approuver (D-0074)

> statut : fait · origine : J-2026-12-15-C · besoin : B-0107 · pour : humain · après : T-0062 · lu : backlog@dbc97f89 · ref : J-2026-12-15-H

Pour Théo, deux minutes. Le hook que tu as validé (D-0074, D-0075) est
écrit et éprouvé, `.claude/hooks/no-foreground-wait.sh` (T-0062) : il
refuse à l'agent, au premier plan, une boucle `while`, `until` ou `for`
qui fait `sleep`, et `gh run watch`, pour que tes messages ne restent
plus en file pendant qu'il attend. Il ne tire qu'une fois déclaré dans
`.claude/settings.json`, fichier protégé que toi seul changes, puis
approuves.

## Les commandes

Dans un terminal Unix (macOS, Linux, WSL ou Git Bash), à la racine de ton
clone de chess, hors de toute session de Claude : `socle approve` refuse
de tourner sous un agent. Une fois la pull request de L-0037 fusionnée,
qui porte le script : sur la branche de travail de l'agent si elle existe
encore, sinon sur une branche neuve du même nom partie de `main` (la
seconde ligne choisit, sans jamais suivre `main`) ; `git push -u origin
HEAD` pousse sur cette branche, jamais ailleurs ; l'agent prend ton
commit dans sa pull request.

```sh
git fetch --prune origin
git switch -C claude/magical-carson-rog1kc origin/claude/magical-carson-rog1kc || git switch --no-track -C claude/magical-carson-rog1kc origin/main
python3 -c 'import json, pathlib; p = pathlib.Path(".claude/settings.json"); s = json.loads(p.read_text(encoding="utf-8")); s["hooks"]["PreToolUse"].append({"matcher": "Bash", "hooks": [{"type": "command", "command": "cd \"${CLAUDE_PROJECT_DIR:-.}\" && .claude/hooks/no-foreground-wait.sh", "timeout": 10}]}); p.write_text(json.dumps(s, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")'
git diff --stat .claude/settings.json
python3 .socle/socle approve --files .claude/settings.json --text "D-0074 : déclarer le hook qui refuse une attente au premier plan"
git add .claude/settings.json memory/requests/
git commit -m "Déclarer le hook qui refuse une attente au premier plan (D-0074)"
git push -u origin HEAD
```

## Ce qui est attendu

- `git diff --stat` : `.claude/settings.json`, 10 lignes ajoutées, aucune
  retirée : un bloc de plus à la fin de la liste `PreToolUse`, dont la
  commande est `cd "${CLAUDE_PROJECT_DIR:-.}" &&
  .claude/hooks/no-foreground-wait.sh`, pour l'outil `Bash`. L'agent a
  rejoué la commande sur une copie du fichier le 15 déc. : rien d'autre
  ne bouge, et la commande déclarée refuse une boucle d'attente.
- `socle approve` répond qu'une demande d'approbation est « écrite et
  validée », sous `memory/requests/` ; le `git add` les emporte.
- Le hook tire dès l'appel d'outil suivant, dans la session même : un
  refus de l'agent qui attendrait au premier plan, et une ligne
  « PreToolUse attente » dans `.claude/hooks-fired.log`.

À la main, sans la commande `python3 -c` : dans la liste `PreToolUse`,
après le dernier bloc, ajouter une virgule puis ce bloc :

```json
{
  "matcher": "Bash",
  "hooks": [
    {
      "type": "command",
      "command": "cd \"${CLAUDE_PROJECT_DIR:-.}\" && .claude/hooks/no-foreground-wait.sh",
      "timeout": 10
    }
  ]
}
```

Ensuite, l'agent ajoute à l'auto-test des hooks le cas qui vérifie la
déclaration (T-0066).

## Fait quand

- [x] le commit de Théo qui déclare le hook est sur la branche, et la CI du socle passe
