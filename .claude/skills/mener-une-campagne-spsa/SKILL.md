---
name: mener-une-campagne-spsa
description: Mener une campagne SPSA sur les runners (spsa.yml), de la reprise au verdict — l'état de départ relu contre les défauts, chaque plage confrontée à la perturbation de départ, le budget, la règle de fin et l'attendu écrits avant, les manches suivies et relevées, le θ arrondi mesuré par les réglages du seul candidat, puis son entrée dans les défauts. À utiliser quand la règle de reprise de B-0017 ouvre une campagne, avant d'écrire son état de départ.
---

# Mener une campagne SPSA

Ce qui rend une campagne lisible s'écrit avant son premier job. Le
pilote et le workflow : `tools/README.md`, « Régler par SPSA », et
l'en-tête de `tools/src/bin/spsa.rs` ; les règles et la reprise :
B-0017 ; la mesure du `θ` : ADR-0043. Ce skill est la procédure des
campagnes du 2 déc. 2026 (J-2026-12-02-I à J-2026-12-03-F) et du
12 déc. (J-2026-12-12-C à J-2026-12-12-V), dont le journal garde les
chiffres.

## 1. Quand

- **Quand elle a été décidée**, plus à chaque réseau embarqué : la
  troisième n'a rien démontré (J-2026-12-22-BE, B-0017). Sur un réseau
  neuf, sa fusion faite et son facteur des marges sondé (F-0008).
- **La place** : seize jobs sur le compte (D-0004), dix pour la
  campagne, douze pour son match ; pas un mardi de 1 h à 5 h 30, heure
  de Paris (le balayage de mutation).

## 2. L'état de départ

- `tools/spsa/n19.txt`, aux défauts du moment. **Sa forme ne change
  pas**, pour que les campagnes se comparent : mêmes paramètres, mêmes
  `c_fin`, mêmes hyperparamètres (B-0017, « Sa forme ») ; un écart est
  une décision écrite à l'étape 4.
- **Relu contre les défauts du moteur** : `cargo test -p
  shallowred-tools --bin spsa` lance
  `chaque_parametre_d_un_etat_est_un_reglage_du_moteur`, qui exige
  chaque paramètre un `reglage!` d'`engine/src/search.rs`, à son défaut,
  dans sa plage.
- Un paramètre nouveau devient d'abord un `reglage!` : le banc d'avant
  aux défauts, un autre par sa seule variable `SR_<NOM>`
  (J-2026-12-02-I).

## 3. Les plages contre la perturbation de départ

**Avant le premier job, chaque plage se confronte à la perturbation de
DÉPART, `c₀ = c_fin · N^γ`, jamais à `c_fin`** : 2,66 × `c_fin` pour
`N` = 16 000 paires et γ = 0,101 (le pas de départ de J-2026-12-02-I,
le `c_k` de l'en-tête du pilote à `k` = 0). C'est elle qui borne le camp
« moins » dès le premier tirage ; lue contre `c_fin`, la règle de
B-0017 laisse passer le biais que J-2026-12-12-C a dû retrouver.

- Pour chaque paramètre, `θ − c₀` et `θ + c₀`, arrondis puis bornés
  comme le pilote les tire (`draw`) : un camp hors de la plage est
  borné, et le gradient faussé. À la manche `m`,
  `c = c_fin · (N / (k + 1))^γ`, `k = m × jobs × paires` : le biais
  dure tant que le camp touche la borne.
- **Un paramètre trop près d'une borne reçoit une décision écrite**
  dans l'entrée de l'étape 4 : abaisser la borne jusqu'à celle de sa
  définition ou d'un invariant, jamais au-delà, le moteur constaté
  cherchant à la borne nouvelle (`SR_<NOM>`, le banc) et le tirage de
  la manche 0 relu ; si elle y est déjà, accepter le biais, chiffré en
  manches et en unités, ou exprimer la grandeur plus finement (B-0017,
  « Des grandeurs à plage large »), arbre des défauts inchangé, avant la
  campagne. Une plage ne bouge jamais pendant la campagne.

**L'exemple : l'état écrit par T-0059** (`tools/spsa/n19.txt`, B-0105).
- `SINGULAR_MARGIN` à 4, plancher 0, `c_fin` 2 : `c₀` = 5,32 ;
  4 − 5,32 = −1,32 s'arrondit à −1, borné à 0. **0 est la borne de sa
  définition** (J-2026-12-12-C) et ne descend plus. À la manche 1,
  `c` = 2,47 et 4 − 2,47 reste dans la plage : à `θ` voisin de 4, le
  biais tient à la manche 0. À décider : l'accepter ainsi chiffré, ou
  une grandeur plus fine.
- `ASPIRATION_DELTA` à 14, plancher 4, `c_fin` 4 : `c₀` = 10,63 (10,64
  au facteur arrondi à 2,66) ; 14 − 10,63 = 3,37, arrondi à 3, borné à
  4 ; à la manche 1, `c` = 4,93, loin du plancher. **Le plancher peut
  descendre jusqu'à 2**, sous lequel l'élargissement de la fenêtre cesse
  d'être strict (J-2026-12-12-C, l'invariant d'`AGENTS.md`).
- Les onze autres en sont loin : `LMP_BASE`, le plus près,
  5 − 2,66 = 2,34 s'arrondit à 2, son plancher, sans être borné. Aucun
  plafond n'est atteint.

## 4. Écrire avant de lancer

Une entrée du journal, sur le modèle de J-2026-12-02-I et J-2026-12-12-C :
- le moteur (commit, réseau, facteur), l'état, chaque paramètre avec sa
  plage, son `c_fin` et la décision de l'étape 3 ;
- **la cadence**, `8+0,08`, celle de la mesure (ADR-0029) ;
- **le budget** : 16 000 paires, huit manches de dix jobs de 200 paires,
  son coût tiré des campagnes relevées (J-2026-12-02-Z, J-2026-12-12-J) ;
- **le bruit attendu**, ~0,3 `c_fin` par paramètre sous l'hypothèse
  nulle (J-2026-12-02-I) ;
- **la règle de fin** de J-2026-12-02-I : une seule chaîne ; une manche
  en échec, non agrégée, se reprend (étape 6) ; aucun arrêt ni
  prolongation sur les valeurs vues ; un paramètre qui finit sur une
  borne se note, sa plage s'élargit à la campagne suivante ; le verdict
  est un match ;
- **l'attendu** : l'Elo du `θ` contre `main`, sa plage et sa confiance,
  le déplacement de chaque paramètre en `c_fin` contre la campagne
  d'avant, et ce qui leur donnerait tort.

Ce commit se fusionne sur `main` **avant** le premier job : la chaîne
lit l'état dans le commit réglé.

## 5. L'essai de chaîne, puis le lancement

- **Un essai de chaîne** si le pilote, `spsa.yml` ou les paramètres ont
  changé depuis la dernière campagne ; sinon, le dire. `manches=2`,
  `jobs=2`, `paires=5`, `cadence=1+0.01` (J-2026-12-02-J) : deux camps
  distincts par job, la manche 1 qui lit la 0 par `etat_run`, la chaîne
  qui s'arrête seule. Son état se jette.
- **Le lancement** : `spsa.yml` sur la référence `main`, où chaque
  manche lance la suivante (une branche supprimée casserait la chaîne) ;
  `commit` le SHA de `main`, `etat` `tools/spsa/n19.txt`, et chaque
  entrée explicite, `manches=8`, `jobs=10`, `paires=200`,
  `cadence=8+0.08`, les défauts du workflow étant d'autres. Au journal :
  le run de la manche 0, l'heure, la fin attendue (~48 minutes par
  manche, J-2026-12-12-J).

## 6. Les manches

- **Chaque attente en arrière-plan**, jamais au premier plan : un
  contrôle programmé à la fin attendue, ou une attente lancée en
  arrière-plan (C-0014@50061edf, D-0074 ;
  `.claude/hooks/no-foreground-wait.sh` refuse la boucle). Rien ne se
  lit pour décider avant la fin.
- **Un job en échec** arrête la chaîne. Runner perdu (« lost
  communication », pas de journal) : relancer les seuls jobs en échec du
  run, qui gardent le SHA, l'état, leur tirage et ceux des autres ;
  « Agréger » relance la suite (J-2026-12-02-V). S'il retombe de même,
  les deux camps de son tirage se rejouent à la main avant toute autre
  relance. Toute autre faute : la manche se rejoue entière depuis le
  dernier `spsa-etat` (`etat_run`), même `commit`, les manches
  restantes. L'incident au journal.

## 7. Le relevé

- **Le `θ` de chaque manche**, lu au journal de son job « Agréger » par
  l'API (`actions/jobs/…/logs`), l'artefact venant d'un hôte que le
  mandataire refuse (J-2026-12-02-Z) ; le final arrondi à l'entier le
  plus proche, comme les camps (`f64::round`) ; chaque déplacement en
  `c_fin`, contre la campagne d'avant et l'attendu ; les paramètres
  contre leurs bornes. L'interprétation à part : un gradient n'est pas
  une preuve de force.
- **Le coût**, job par job : heures de runner, durée, secondes par
  partie, contre le budget écrit.

## 8. Le match du `θ`

- **ADR-0043** : candidat et référence, le même SHA de `main`, dont le
  moteur est celui réglé (`git diff` vide sur `engine/`, `reseaux/`, les
  manifestes et la configuration de Cargo, sinon le dire) ;
  `reglages_candidat` porte les `SR_<NOM>=<entier>` du `θ` arrondi. Le
  banc du candidat, construit en local avec elles, se note.
- **La file reconnaît ses jobs à leur titre, que GitHub coupe à 512
  octets** (J-2026-12-28-P) : retirer une grandeur dont l'arrondi rend son
  défaut, même binaire ; au-delà, un seul réglage les pose toutes
  (J-2026-12-27-D).
- **Le skill `lancer-un-match`**, à `8+0,08` : en deux temps sous ~4 Elo
  attendus (ADR-0054), un regard de vingt-quatre jobs au-dessus ;
  l'attendu de l'étape 4, sans retouche. D'abord un essai de trente
  parties à `1+0,01` : noms acceptés, binaires distincts, titre entier.
- Le relevé : le skill `rendre-un-verdict`.

## 9. L'entrée dans les défauts

- **Gagnant** : `rendre-un-verdict`, « Un `θ` de SPSA ». Dans une copie
  jetable, le `θ` dans les défauts, chaque test qui tombe relevé avec sa
  valeur nouvelle (J-2026-12-12-K), `tools/verify.sh` vert ; puis la
  demande qui les nomme un à un (skill `socle-request` ; D-0057,
  D-0070), les changements attendant en rustine à l'attic
  (J-2026-12-12-U).
- **Validée**, un commit : les treize défauts relus contre le nom des
  runs ; les tests de la demande, eux seuls ; la référence du banc
  (`README.md`, `AGENTS.md`, `engine/tests/bench_reference.rs`) ;
  `tools/spsa/n19.txt` aux défauts nouveaux, son en-tête récrit ; **les
  commentaires qui citent une valeur ancienne**, cherchés par `grep`
  dans `engine/src/`, `tools/src/` et `tools/README.md`, pas seulement
  ceux des `reglage!` (J-2026-12-03-F, J-2026-12-12-W) ; la table de
  l'attic ; `tools/verify.sh` en entier.
- **F-0010 récrit** : la ligne des marges et constantes, et celle de
  chaque paramètre qui a la sienne. Puis le balayage de mutation, sa
  prédiction écrite avant.
- **Perdant** : les défauts restent, F-0010 porte la borne, et la règle
  de reprise dit si la suivante se lance d'office.
