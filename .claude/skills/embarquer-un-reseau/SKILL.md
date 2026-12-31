---
name: embarquer-un-reseau
description: Faire d'un réseau NNUE entraîné le réseau qui joue — le candidat au code de sa référence, la confrontation à l'entraîneur, la sonde des marges, le match, puis, s'il gagne, la fusion et ce qui suit (les faits, la vitesse, la force, le balayage). À utiliser pour chaque réseau sorti d'une séance qui pourrait remplacer le réseau embarqué ; la séance elle-même suit preparer-une-seance.
---

# Embarquer un réseau

Un réseau mal branché ne fait rien planter : il joue mal. Chaque étape
ci-dessous a rattrapé, au moins une fois, une faute qu'aucune autre ne
voyait. Les règles sont dans `AGENTS.md` (les invariants du réseau, « ce
réseau est celui qu'a entraîné bullet ») ; les récits des embarquements,
du n° 7 au n° 20, au journal. Ce skill appelle les skills `sonder-les-marges`,
`lancer-un-match`, `rendre-un-verdict`, `mesurer-l-inference` et
`situer-le-moteur`, sans les recopier.

## 1. Le candidat

- **Le réseau est celui qu'a entraîné bullet** : la confrontation que
  `tools/nnue-train` imprime au bout de l'entraînement tient son critère
  (écart médian ≤ 15 centièmes, maximal ≤ 50) ; sinon, il ne se mesure pas.
- **`tools/candidat-reseau.py`** en fait l'embarqué : le réseau de
  `reseaux/`, le bloc de doc d'`EMBEDDED`, la table `CONFRONTATION` du test
  `le_reseau_embarque_evalue_comme_son_entraineur` recopiée de la sortie.
  `largeur=N`, `seaux=N` et `seaux_sortie=N` partent de l'architecture en
  place, et une
  option ou une valeur qu'il ne sait pas écrire le fait échouer avant
  toute écriture (B-0072) ; **les tests `nnue` en release**, qui chargent
  le réseau embarqué, vérifient le reste, et passent avant le commit,
  après `cargo fmt -p shallowred` (le script le demande en tête).
- **Une largeur ou une architecture qui change fait aussi tourner les tests de
  l'entraîneur**, `cargo test --release --locked` dans `tools/nnue-train` : il a
  son propre espace de travail, que ni `tools/verify.sh` ni le crible ne
  lancent, et il lit la largeur du moteur (J-2026-12-31-F).
- **Un réseau à couches se cale et se range d'abord**, sans réentraîner :
  `tools/attic/t0203-caler-et-ranger.patch`, sur les activations d'une
  centaine de parties, puis `sat.py` sur d'autres. Il rend ~3 % de temps au
  même arbre et rapproche l'inférence de l'entraîneur ; le brut mis en
  match perdrait quelques Elo pour rien (J-2026-12-29-F). Le fichier calé
  porte son propre nom et sa confrontation ; le brut reste sous `reseaux/`.
- **Au code de sa référence au bit près** : `git diff` sur `engine/` ne
  montre que `engine/src/nnue.rs`, plus `NETWORK_MARGIN_PERCENT`
  (`engine/src/search.rs`) si le candidat porte son facteur ; une
  référence plus ancienne que le code du jour se recommite sur lui. Une architecture neuve se mesure contre une
  base entraînée sur les mêmes données (skill `preparer-une-seance`).
- Le commit, puis sa révocation aussitôt, poussés d'un seul push et
  fusionnés en `merge` (skill `lancer-un-match`, J-2026-12-08-J).

## 2. Avant le match

- **La sonde des marges** (skill `sonder-les-marges`) : le candidat joue au
  facteur de `main` (F-0008), ou porte le sien, mesuré d'abord.
- **Les nœuds par seconde au rejeu** (skill `mesurer-l-inference`,
  `--nps`) : un réseau plus large coûte du temps, et l'attendu du match
  en tient compte.
- **Le crible de mutation**, quand le code d'`engine/` change avec le
  réseau — une largeur, des seaux, une architecture : `mutation.yml` par
  `workflow_dispatch`, entrée `commit` sur le candidat, sa prédiction
  écrite avant. Un réseau seul, au code de `main` au bit près, n'en
  demande pas (N8tw50s800, N9w50s800).
- **Le match** (skill `lancer-un-match`) : contre le réseau qui joue, à
  `8+0,08`, son attendu et son critère écrits avant ; deux réseaux
  candidats contre la même base se départagent par leur match direct.

## 3. Le verdict

Par le skill `rendre-un-verdict`. Un gain démontré embarque le réseau :
révoquer la révocation, `tools/verify.sh` en entier, la pull request. Le
banc fait main ne bouge pas ; l'empreinte du réseau que vérifie
`tools/binaires.sh` change, et la CI exige la même sur les quatre
systèmes. La version web se republie seule (`pages.yml`).

La table `CONFRONTATION` du test du réseau embarqué se recopie de la
sortie de l'entraîneur sans redemander à Théo, et les réseaux de test de
`nnue-validation` suivent la largeur du binaire : D-0039 le valide, pour
chaque réseau embarqué. Tout autre changement de ces tests (la
tolérance, les positions, une suppression) lui revient. Recopier, c'est
retrouver chaque ligne telle quelle dans le fichier `.sortie.txt` du
réseau, et le dire au journal.

## 4. Après l'embarquement

- **Les faits** : F-0007 (le réseau qui joue, ses données, son verdict),
  F-0008 si le facteur change ou se confirme ; une ligne de F-0009 si le
  réseau tranche un réglage de l'entraînement.
- **Le `README.md`** : ses « Remerciements » nomment chaque réseau de
  `reseaux/` qui a appris sur les données de Leela, embarqué ou non
  (ADR-0030) ; un tel réseau embarqué y dit depuis quand.
- **Le balayage de mutation après la fusion** (`mutation.yml`,
  `workflow_dispatch`), sa prédiction écrite avant : chaque fichier à son
  plafond quand seul le réseau a changé, les tests de recherche et le banc
  évaluant à la main ; sinon, ce qu'a rendu le crible.
- **La force absolue** (skill `situer-le-moteur`) : plus de série à chaque
  réseau (D-0105) ; elle se joue quand les gains entrés depuis la
  précédente atteignent ~+40 Elo à cadence longue, ou quand Théo la
  demande. Ajouter le gain du réseau à ce compte. Pour le réseau qui sort
  de JA-0004, cette série est B-0096 : elle se joue sur le banc que
  JA-0008 a vérifié avant l'embarquement (D-0054, D-0059).
- **Le contrôle à `60+0,6`** (D-0004, B-0149) : `main` contre le dernier
  moteur contrôlé à cette cadence, nommé dans l'entrée du contrôle d'avant,
  quatre jobs de 330 parties, ± 8,5 Elo. Il dit si ce qui est entré à
  `8+0,08` tient à cadence longue ; ce n'est pas un verdict de fusion. Son
  attendu et son critère s'écrivent avant (l'exemple : J-2026-12-22-BF).
- **Les données** : le réseau qui joue devient l'étiqueteur des
  générations suivantes (B-0024).
- **Les réglages de la recherche** : une campagne SPSA sur le réseau, **qui
  ne s'ouvre plus d'office depuis la troisième** (J-2026-12-22-BE) : elle se
  décide avant, son coût contre ce que d'autres chantiers achètent du même
  temps de runner (B-0017, sa règle de reprise). B-0100 la rejoint, sorti de la réserve dans le même jalon
  qu'elle, s'il est encore ouvert : la marge du test de l'extension
  négative, que chaque `θ` déplace (D-0058).

## 5. Le prochain réseau, embarqué ou non

À chaque verdict de réseau, et chaque fois que la carte de Théo se libère,
l'agent propose le réseau suivant sans attendre qu'on le lui demande
(C-0028).

- **Relire les pistes** : les lignes de F-0009, colonne « ensuite », et les
  besoins de réseau du backlog, ceux en réserve compris, dont un
  déclencheur a pu passer. Le verdict qu'on vient de rendre dit laquelle
  monte : le volume qui paie encore appelle des données ou des passes ;
  s'il ne paie plus, la forme change.
- **La poser à Théo** : le réseau, son gain attendu et sa confiance, ses
  heures de carte ; s'il y consent, le skill `preparer-une-seance`. Ce que
  Théo a déjà écarté ne revient qu'avec un fait neuf.
- **Sinon, écrire pourquoi** au journal, avec ce qui rouvrira la question,
  et le lui dire au récap. La tâche du réseau ne se ferme pas avant.
