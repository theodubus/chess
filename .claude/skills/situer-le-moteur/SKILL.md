---
name: situer-le-moteur
description: Lancer, relever et inscrire une série de force absolue du moteur contre des moteurs classés par la CCRL (classes.yml), ou l'étalonnage de ce banc ; contre Stockfish bridé (force.yml), hors de la routine depuis D-0043. À utiliser après chaque réseau embarqué, ou quand Théo demande où en est la force, avant d'en dire le moindre chiffre. Jamais pour juger un changement, qui se mesure contre notre jumeau (rendre-un-verdict).
---

# Situer le moteur sur une échelle extérieure

Une série **situe** le moteur ; elle ne tranche rien. Ce que l'échelle de
Stockfish bridé fait d'un écart est F-0012 ; la force relevée et le niveau
en cours, F-0011 ; ce que font les deux workflows, `tools/README.md`,
« Situer le moteur ». Ce skill est la procédure des séries de septembre à
novembre 2026, dont le journal garde le protocole et les relèves (C13).

**La routine, depuis le 23 déc. 2026 (D-0105)** : une série contre les
moteurs classés de sa force, par `classes.yml`, quand les gains entrés
depuis la précédente atteignent ~+40 Elo une fois ramenés à la cadence
longue (× 0,75 depuis `8+0,08`, J-2026-12-23-A), ou quand Théo la demande ;
plus après chaque réseau embarqué. En dessous, deux séries à ± 20 ne se
séparent pas : +16 ne se voit qu'une fois sur cinq. Le contrôle à `60+0,6`
de chaque réseau reste (skill `embarquer-un-reseau`). Stockfish bridé (`force.yml`) n'y entre plus : la série à
3 190 (T-0017) a été la dernière, et le workflow reste comme outil, qui
ne se lance que sur une demande de Théo ou pour rejouer une mesure
ancienne.

## 1. Avant de lancer : l'attendu, écrit

- **Ce que la série mesure** : tout ce qui a changé depuis la série
  précédente, réseau, recherche et binaire, pas le seul dernier
  changement. Le nommer, avec ce que notre jumeau en a mesuré.
- **L'attendu**, avec sa confiance : une estimation et une plage. Contre
  Stockfish bridé, la plage part de l'écart du jumeau et des facteurs de
  F-0012, qui ne se séparent pas les uns des autres : elle est large, et
  s'écrit telle quelle, plus l'incertitude de la série précédente. Jamais
  un facteur choisi au juger.
- **Le score attendu** doit tomber entre 10 et 90 % : sinon, changer de
  niveau, ou d'adversaire, avant de lancer, et le dire.
- **Le seuil de séparation** : l'écart à la série précédente n'est séparé
  de zéro que s'il dépasse √(±₁² + ±₂²), les ± étant ceux des deux
  séries, déjà des demi-intervalles à 95 %. L'écrire, pour ne pas lire
  après coup un écart que le bruit explique.

## 2. Lancer

- **`force.yml`**, hors de la routine (D-0043) : 300 parties par série, à 60+0,6, la cadence où
  Stockfish a étalonné `UCI_Elo` ; **la taille ne change pas**, décision
  de Théo du 21 oct. 2026 (J-2026-11-18-AE). Le niveau s'écrit dans
  l'entrée `elo`, jamais par son défaut. Les niveaux se comparent entre
  eux tant que F-0012 tient l'échelle cohérente : un niveau neuf se lit
  contre le précédent sous cette hypothèse, dite dans l'attendu ; un pont,
  le même moteur aux deux niveaux, ne se paie que si un écart la met en
  doute. Le binaire AVX2, le défaut.
- **`classes.yml`** : à l'équivalent 40/15 du runner, la cadence que Théo
  vise ; une note se lit sur la liste 40/15, à 1 CPU. Une autre cadence
  n'éprouve que la chaîne. La première série éclaire large, plusieurs
  adversaires de notes étagées ; les suivantes se resserrent sur ceux qui
  tombent à moins de ~150 de notre estimation : depuis le 30 nov. 2026,
  Willow, akimbo et Texel (3 443 à 3 480), et Stockfish 19 non bridé
  (3 628) en ancre du haut, avec moins de parties pour commencer (D-0043).
  **Tant qu'il est à plus de ~100 de l'estimation, il se dit à part**, hors
  du combiné (D-0051, D-0105).
  Un job tient seize parties, le défaut : chaque adversaire demande
  plusieurs jobs, graines distinctes, ~200 parties pour une marge de ± 50
  environ ; le dire en heures de runner avant de lancer.
- **L'étalonnage du banc** (`classes.yml`, entrée `etalonnage`) : deux
  moteurs classés l'un contre l'autre, dans les conditions d'une série ;
  le premier fut Mr Bob contre Demolito (B-0088). L'attendu est l'écart
  de la liste ; la puissance, la marge du match à l'effectif prévu,
  composée avec celles des deux notes, écrite avant.
- Le moteur mesuré est un commit de `main`, nommé dans l'attendu.

## 3. Relever

- **Les anomalies** : coups illégaux, moteur perdu, pertes au temps. Un
  coup illégal ou un moteur perdu : la série ne vaut rien tant qu'il y en
  a un.
- **Une perte au temps se juge à sa cause** (B-0094, D-0052) :
  - **notre moteur** : jamais ignorée, un défaut à corriger, et la série
    attend le correctif ;
  - **l'adversaire, par sa propre gestion du temps** : la partie compte,
    sans rejeu, la liste l'ayant comptée de même sous le même contrôle
    répété ;
  - **le banc** (runner figé, arbitre, deux moteurs qui dépassent sur la
    même machine) : la partie se rejoue, ses paires écartées.

  **Ce qui établit la cause**, dans le journal du job
  (`actions/jobs/…/logs`) : le moteur qui dépasse, par la ligne de la
  partie (`Finished game N (blancs vs noirs): … {Black loses on time
  (710ms overrun)}`) ; l'ampleur du dépassement, rapportée au temps qui
  restait ; pour l'adversaire, son source à son tag, qui doit en donner le
  mécanisme (une borne dure au-delà du temps restant, un arrêt doux
  sauté), et les dépassements tomber là où il les place ; les horodatages
  du journal, où un trou commun aux deux parties en cours dit le banc. Une
  cause qui ne s'établit pas se dit telle. Dans tous les cas, **la lecture
  sans les paires touchées se rapporte à côté** de la lecture entière.
- **Les avertissements, par moteur et par nature**, tels que le résumé les
  compte, la ligne elle-même lue dans le journal du job quand la nature
  ne suffit pas ; l'artefact, lui, est servi par un hôte que le proxy
  refuse. Contre Stockfish,
  « Bestmove does not match beginning of last PV » est son bridage.
  Côté ShallowRed, « PV continues after fifty-move rule » ou « … after
  threefold repetition » est la signature connue de F-0013, à son taux ;
  une autre nature, ou une hausse nette, est un défaut neuf.
- **Contre Stockfish bridé** (`force.yml`) :
  - le runner, en tête du résumé : modèle, banc, profondeur en 250 ms.
    Stockfish bridé jouant à profondeur fixe, un runner plus lent ne peut
    que nous sous-estimer ; le dire quand deux séries diffèrent ;
  - le score, l'écart au niveau et l'estimation avec son ±, confrontés à
    l'attendu ; hors de 10 à 90 %, la série ne se lit pas ;
  - l'écart à la série précédente avec son ±, et le facteur
    d'écrasement au point qu'il donne, avec son intervalle.
- **Contre un moteur classé** (`classes.yml`) :
  - le runner : le banc de Stockfish 10 chargé et la cadence qui en sort.
    La cadence suivant le runner, sa vitesse ne biaise pas l'estimation
    comme contre Stockfish bridé ;
  - un job coupé au plafond garde ses paires finies : son résumé en rend
    le vecteur, par `tools/paires.sh`, et les parties écartées sans leur
    jumelle (B-0091). Il se met en commun comme les autres, sans
    relecture à la main ;
  - les jobs d'un même adversaire se réunissent avant toute lecture.
    `tools/mettre-en-commun.sh` ne refuse deux vecteurs égaux que si le
    hasard ne l'explique pas (B-0068) : parmi dix jobs de dix paires, il
    les met en commun et le dit. Un refus se lit d'abord comme le même
    match passé deux fois ; les graines vérifiées distinctes sur les
    résumés, c'est le hasard, une mise en commun sur cent au plus, et le
    job se relance plutôt que de sommer à la main, ce qui sauterait le
    contrôle d'homogénéité ;
  - par adversaire, l'estimation est sa note plus l'écart, la marge
    composant celle du match et celle de la note ;
  - plusieurs adversaires se combinent à l'inverse de leur variance, après
    avoir vérifié qu'ils s'accordent : un désaccord dit une mise à
    l'échelle propre à un adversaire, et se rapporte séparément ;
  - **un étalonnage**, ses jobs réunis de même, se lit par le biais du
    banc que rend le résumé, avec sa marge : dans elle, le banc retrouve
    la liste ; hors d'elle, le biais se nomme dans F-0011, avec chaque
    estimation qu'il touche, et ne se retranche jamais en silence.

## 4. Inscrire

- **F-0011** : la nouvelle estimation, sa série ou ses adversaires, son
  runner et sa date ; une nouvelle preuve. Le `README.md` n'en porte pas
  le chiffre.
- **F-0012**, si la série ajoute un point au facteur d'écrasement ou un
  pont entre deux niveaux.
- **Au journal**, une entrée datée : l'attendu, les runs, le tableau de la
  série et sa lecture.
- Le sujet du backlog qui portait la série (B-0014, ou celui du réseau
  embarqué) coche sa case.
