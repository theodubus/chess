#!/usr/bin/env python3
"""Fait d'un réseau de `reseaux/` le réseau embarqué, pour un candidat.

    python3 tools/candidat-reseau.py <dépôt> <fichier de base> "<doc, une phrase>" [largeur=N] [seaux=N] [seaux_sortie=N] [couches=L1xL2[+carres]|aucune] [menaces=oui|non] [confrontation=sortie|test]

Écrit dans la session du 5 nov. 2026 (n° 22), rangé au dépôt le 11 nov. :
il vivait dans le conteneur, qu'un changement de session efface. Ensuite :
`cargo fmt -p shallowred`, les tests `nnue` en release, puis le candidat
commité et révoqué aussitôt (skill `embarquer-un-reseau`).

`<fichier de base>` : `n10r10h512-768x10hm-512-s8-800` — on lit `.sortie.txt`
à côté, et le `.bin` doit y être. Remplace le bloc de doc d'EMBEDDED, son
`include_bytes!`, la référence de la sortie dans le test de confrontation et
la table CONFRONTATION elle-même, recopiée de la section « 3. Le moteur
contre l'entraîneur » de la sortie. La doc commence par « Le réseau que le
binaire embarque », la phrase qui retrouve le bloc au passage suivant.

L'architecture part de celle que porte `engine/src/nnue.rs`, quelle qu'elle
soit (B-0072) : `largeur=N` remplace la valeur de `HIDDEN`, un entier
positif ; `seaux=N` pose `KING_BUCKETS_N` dans `ARCH`, l'une des
dispositions que `nnue.rs` définit ; `seaux_sortie=N` y pose le nombre de
seaux de sortie, de 1 à 32 (T-0165) ; `couches=L1xL2` pose dans `ARCH` les
couches denses d'un réseau multicouche, `l1` et `l2` sorties, `+carres` s'il
a la double activation (`Layers::dual`), de 1 à
`MAX_L1` et `MAX_L2` que `nnue.rs` définit, et `couches=aucune` les retire
(T-0075) ; `menaces=oui` y pose les entrées de menaces (ADR-0057),
`menaces=non` les retire. Chacune change exactement une ligne, ou aucune si la valeur est
déjà celle en place.

`confrontation=test` (T-0075) : pour un réseau requantifié sans réentraîner
(ADR-0048), dont la sortie garde la confrontation refusée à l'ancien
format, la table vient du test de `nnue.rs` qui charge déjà
`reseaux/<base>.bin` et rejoue sa confrontation à chaque build — le moteur
au format du jour. Ses dix-huit positions et sa colonne de l'entraîneur
doivent retomber ligne à ligne sur la section 3 de la sortie, que la
requantification ne change pas, l'entraîneur évaluant en flottants ; le
critère se recalcule sur la table, comme le test le calcule (médian
`écarts[n / 2]`, maximal le plus grand). `confrontation=sortie`, le
défaut, lit la table de la sortie. **Avec une première couche de seize
sorties, le candidat joue à huit bits (ADR-0058) quand ce test lit le réseau
en `i16`** : la colonne du moteur est alors à relever dans le message d'échec
du test du réseau embarqué, celle de l'entraîneur restant bonne.

Tout se vérifie avant la seule écriture, celle de `nnue.rs` : une option
inconnue ou donnée deux fois, une valeur que le script ne sait pas écrire,
une sortie sans ses 18 lignes ou dont le critère n'est pas tenu (médian
≤ 15, maximal ≤ 50), un `nnue.rs` dont l'architecture ne se lit pas — le
script échoue sans rien toucher. Des refus explicites, pas des `assert`,
que `python3 -O` sauterait. Le test : `engine/tests/candidat_reseau.rs`.
"""
import re
import sys
import textwrap
from pathlib import Path

USAGE = (
    'usage : candidat-reseau.py <dépôt> <fichier de base> "<doc, une phrase>"'
    " [largeur=N] [seaux=N] [seaux_sortie=N] [couches=L1xL2[+carres]|aucune] [menaces=oui|non]"
    " [confrontation=sortie|test]"
)
OPTIONS = ("largeur", "seaux", "seaux_sortie", "couches", "menaces", "confrontation")
DEBUT_TABLE = "        const CONFRONTATION: [(&str, i32, i32); 18] = [\n"
FIN_TABLE = "        ];\n"
ENTREE = re.compile(r'\(\s*"([^"]+)",\s*(-?\d+),\s*(-?\d+),?\s*\)')
ANCRE_DOC = "Le réseau que le binaire embarque"
# La constante du réseau embarqué, sur une ligne ou sur deux : `rustfmt` la
# coupe après le `=` quand le nom du réseau la fait passer cent colonnes, le
# cas de n10r16h384mg400.
EMBARQUE = re.compile(r'const EMBEDDED: &\[u8\] =\s+include_bytes!\("[^"]*"\);\n')

HIDDEN = re.compile(r"(?m)^pub const HIDDEN: usize = (\d+);$")
DEBUT_ARCH = "pub const ARCH: Arch = Arch {\n"
SEAUX = re.compile(r"(?m)^    king_buckets: (None|Some\(KING_BUCKETS_(\d+)\)),$")
DISPOSITIONS = re.compile(r"(?m)^pub const KING_BUCKETS_(\d+): \[u8; 32\] = \[$")
SORTIES = re.compile(r"(?m)^    output_buckets: (\d+),$")
# L'assertion à la compilation de `nnue.rs` : de 1 à 32 seaux de sortie, une
# position ayant 32 pièces au plus.
MAX_SORTIES = 32
MENACES = re.compile(r"(?m)^    threats: (true|false),$")
COUCHES = re.compile(r"(?m)^    layers: (?:None|Some\(Layers \{ l1: (\d+), l2: (\d+), dual: (true|false) \}\)),$")
MAX_COUCHE = re.compile(r"(?m)^(?:pub )?const MAX_(L1|L2): usize = (\d+);$")


def echec(message):
    """Refuse, avant toute écriture : rien n'a encore été touché."""
    sys.exit(f"candidat-reseau : {message} — rien n'est écrit")


def lire_options(arguments):
    options = {}
    for argument in arguments:
        cle, egal, valeur = argument.partition("=")
        if not egal:
            echec(f"« {argument} » n'est pas une option `clé=valeur`")
        if cle not in OPTIONS:
            echec(f"option inconnue « {cle} » : seules {' et '.join(OPTIONS)} existent")
        if cle in options:
            echec(f"option « {cle} » donnée deux fois")
        options[cle] = valeur
    return options


def bloc_arch(s):
    """Les bornes du bloc `ARCH`, l'architecture du binaire."""
    a = s.find(DEBUT_ARCH)
    b = s.find("\n};\n", a)
    if a < 0 or b < 0:
        echec("le bloc `pub const ARCH: Arch = Arch {` ne se lit pas dans nnue.rs")
    return a, b


def ecrire_couches(couches):
    """`aucune`, ou `L1xL2[+carres]`, comme l'option les écrit."""
    if couches is None:
        return "aucune"
    l1, l2, doubles = couches
    return f"{l1}x{l2}" + ("+carres" if doubles else "")


def ligne_couches(couches):
    """La ligne `layers` du bloc `ARCH` pour ces couches."""
    if couches is None:
        return "    layers: None,"
    l1, l2, doubles = couches
    return f"    layers: Some(Layers {{ l1: {l1}, l2: {l2}, dual: {'true' if doubles else 'false'} }}),"


def table_du_test(s, base):
    """La table `CONFRONTATION` du test qui charge `reseaux/<base>.bin`,
    hors de la ligne d'`EMBEDDED` : `(fen, moteur, entraîneur)` par ligne."""
    cible = f'include_bytes!("../../reseaux/{base}.bin")'
    embarque = [m.span() for m in EMBARQUE.finditer(s)]
    positions = [m.start() for m in re.finditer(re.escape(cible), s)]
    positions = [p for p in positions if not any(a <= p < b for a, b in embarque)]
    if len(positions) != 1:
        echec(f"{len(positions)} tests de nnue.rs chargent reseaux/{base}.bin, il en faut un")
    a = s.rfind(DEBUT_TABLE, 0, positions[0])
    if a < 0:
        echec(f"aucune table CONFRONTATION avant le test qui charge reseaux/{base}.bin")
    b = s.find(FIN_TABLE, a)
    if b < 0 or b > positions[0]:
        echec(f"la table du test qui charge reseaux/{base}.bin ne se lit pas")
    return [(f, int(m), int(e)) for f, m, e in ENTREE.findall(s, a + len(DEBUT_TABLE), b)]


def architecture(s):
    """La largeur, les seaux de roi, les seaux de sortie, les couches denses et
    les menaces en place, lus dans `nnue.rs`."""
    largeurs = HIDDEN.findall(s)
    if len(largeurs) != 1:
        echec(f"{len(largeurs)} lignes `pub const HIDDEN: usize = N;` dans nnue.rs, il en faut une")
    a, b = bloc_arch(s)
    seaux = SEAUX.findall(s, a, b)
    if len(seaux) != 1:
        echec(f"{len(seaux)} lignes `king_buckets:` lisibles dans le bloc ARCH, il en faut une")
    ligne, nombre = seaux[0]
    sorties = SORTIES.findall(s, a, b)
    if len(sorties) != 1:
        echec(f"{len(sorties)} lignes `output_buckets:` lisibles dans le bloc ARCH, il en faut une")
    couches = COUCHES.findall(s, a, b)
    if len(couches) != 1:
        echec(f"{len(couches)} lignes `layers:` lisibles dans le bloc ARCH, il en faut une")
    l1, l2, doubles = couches[0]
    couches = (int(l1), int(l2), doubles == "true") if l1 else None
    menaces = MENACES.findall(s, a, b)
    if len(menaces) != 1:
        echec(f"{len(menaces)} lignes `threats:` lisibles dans le bloc ARCH, il en faut une")
    return int(largeurs[0]), (nombre or ligne), int(sorties[0]), couches, menaces[0] == "true"


def bornes_couches(s):
    """`MAX_L1` et `MAX_L2`, les plus grandes couches que le moteur évalue."""
    bornes = dict(MAX_COUCHE.findall(s))
    if len(MAX_COUCHE.findall(s)) != 2 or set(bornes) != {"L1", "L2"}:
        echec("`MAX_L1` et `MAX_L2` ne se lisent pas, une fois chacune, dans nnue.rs")
    return int(bornes["L1"]), int(bornes["L2"])


def main(arguments):
    if len(arguments) < 3:
        sys.exit(USAGE)
    depot, base, doc = arguments[:3]
    options = lire_options(arguments[3:])

    nnue = Path(depot) / "engine/src/nnue.rs"
    s = nnue.read_text(encoding="utf-8")
    largeur, seaux, sorties, couches, menaces = architecture(s)
    dispositions = DISPOSITIONS.findall(s)

    # Les valeurs demandées, refusées si le script ne sait pas les écrire.
    if "largeur" in options:
        if not re.fullmatch(r"[1-9][0-9]*", options["largeur"]):
            echec(f"largeur « {options['largeur']} » : un entier positif, sans signe ni zéro en tête")
        nouvelle_largeur = int(options["largeur"])
    else:
        nouvelle_largeur = largeur
    if "seaux" in options:
        if options["seaux"] not in dispositions:
            echec(
                f"seaux « {options['seaux']} » : nnue.rs ne définit que "
                + ", ".join(f"KING_BUCKETS_{n}" for n in dispositions)
            )
        nouveaux_seaux = options["seaux"]
    else:
        nouveaux_seaux = seaux
    nouvelles_sorties = sorties
    if "seaux_sortie" in options:
        valeur = options["seaux_sortie"]
        if not re.fullmatch(r"[1-9][0-9]?", valeur) or int(valeur) > MAX_SORTIES:
            echec(f"seaux_sortie « {valeur} » : un entier de 1 à {MAX_SORTIES}, sans signe ni zéro en tête")
        nouvelles_sorties = int(valeur)
    if "couches" in options:
        valeur = options["couches"]
        if valeur == "aucune":
            nouvelles_couches = None
        else:
            m = re.fullmatch(r"([1-9][0-9]*)x([1-9][0-9]*)(\+carres)?", valeur)
            if not m:
                echec(f"couches « {valeur} » : `L1xL2` ou `L1xL2+carres`, deux entiers positifs sans zéro en tête, ou `aucune`")
            max_l1, max_l2 = bornes_couches(s)
            nouvelles_couches = (int(m.group(1)), int(m.group(2)), m.group(3) is not None)
            if nouvelles_couches[0] > max_l1 or nouvelles_couches[1] > max_l2:
                echec(f"couches « {valeur} » : le moteur évalue au plus {max_l1}x{max_l2}")
    else:
        nouvelles_couches = couches
    nouvelles_menaces = menaces
    if "menaces" in options:
        if options["menaces"] not in ("oui", "non"):
            echec(f"menaces « {options['menaces']} » : `oui` ou `non`")
        nouvelles_menaces = options["menaces"] == "oui"

    if not doc.startswith(ANCRE_DOC):
        echec(f"la doc commence par « {ANCRE_DOC} », qui retrouve le bloc au passage suivant")
    if not (Path(depot) / f"reseaux/{base}.bin").is_file():
        echec(f"reseaux/{base}.bin n'existe pas")

    source = options.get("confrontation", "sortie")
    if source not in ("sortie", "test"):
        echec(f"confrontation « {source} » : `sortie` ou `test`")

    # La confrontation, recopiée de la sortie de l'entraînement.
    sortie = (Path(depot) / f"reseaux/{base}.sortie.txt").read_text(encoding="utf-8")
    i = sortie.rfind("== 3. Le moteur contre l'entraîneur ==")
    if i < 0:
        echec(f"reseaux/{base}.sortie.txt n'a pas de section « 3. Le moteur contre l'entraîneur »")
    lignes = []
    critere = None
    for ligne in sortie[i:].splitlines()[1:]:
        m = re.match(r"\s*(-?\d+)\s+(-?\d+)\s+écart\s+\d+\s+(.+?)\s*$", ligne)
        if m:
            lignes.append((m.group(3), int(m.group(1)), int(m.group(2))))
            continue
        m = re.match(r"\s*écart médian (\d+) \(admis 15\), maximal (\d+) \(admis 50\)", ligne)
        if m:
            critere = (int(m.group(1)), int(m.group(2)))
            break
    if len(lignes) != 18:
        echec(f"{len(lignes)} lignes de confrontation, il en faut 18")
    if source == "test":
        # La table du test, au moteur du jour, retombant ligne à ligne sur
        # les positions et l'entraîneur de la sortie ; le critère, recalculé.
        table = table_du_test(s, base)
        if len(table) != 18:
            echec(f"{len(table)} lignes dans la table du test, il en faut 18")
        for (fen, _, entraineur), (fen_t, _, entraineur_t) in zip(lignes, table):
            if (fen, entraineur) != (fen_t, entraineur_t):
                echec(f"la table du test ne retombe pas sur la sortie : « {fen_t} », {entraineur_t}")
        lignes = table
        ecarts = sorted(abs(moteur - entraineur) for _, moteur, entraineur in table)
        critere = (ecarts[len(ecarts) // 2], ecarts[-1])
    if not critere or critere[0] > 15 or critere[1] > 50:
        echec(f"critère non tenu : {critere}")

    # Le bloc de doc et l'include.
    a = s.find(f"/// {ANCRE_DOC}")
    embarque = EMBARQUE.search(s, a) if a >= 0 else None
    if embarque is None:
        echec("le bloc de doc d'EMBEDDED ne se lit pas dans nnue.rs")
    c = embarque.end()
    corps = "\n".join("/// " + l for l in textwrap.wrap(doc, 74))
    s = (
        s[:a]
        + corps
        + "\n"
        + f'const EMBEDDED: &[u8] = include_bytes!("../../reseaux/{base}.bin");\n'
        + s[c:]
    )

    # La référence de la sortie dans le test.
    s, n = re.subn(
        r"relevés dans `reseaux/[^`]+\.sortie\.txt`",
        f"relevés dans `reseaux/{base}.sortie.txt`",
        s,
    )
    if n != 1:
        echec(f"{n} références « relevés dans `reseaux/….sortie.txt` » dans nnue.rs, il en faut une")

    # La table.
    debut = "        const CONFRONTATION: [(&str, i32, i32); 18] = [\n"
    a = s.find(debut)
    b = s.find("        ];\n", a)
    if a < 0 or b < 0:
        echec("la table CONFRONTATION ne se lit pas dans nnue.rs")
    texte = debut
    for fen, moteur, bullet in lignes:
        texte += f'            ("{fen}", {moteur}, {bullet}),\n'
    texte += "        ];\n"
    s = s[:a] + texte + s[b + len("        ];\n") :]

    # L'architecture, depuis celle en place : une ligne chacune, ou aucune.
    if nouvelle_largeur != largeur:
        s = HIDDEN.sub(f"pub const HIDDEN: usize = {nouvelle_largeur};", s)
    if nouveaux_seaux != seaux:
        a, b = bloc_arch(s)
        ligne = f"    king_buckets: Some(KING_BUCKETS_{nouveaux_seaux}),"
        s = s[:a] + SEAUX.sub(ligne, s[a:b]) + s[b:]
    if nouvelles_sorties != sorties:
        a, b = bloc_arch(s)
        s = s[:a] + SORTIES.sub(f"    output_buckets: {nouvelles_sorties},", s[a:b]) + s[b:]
    if nouvelles_couches != couches:
        a, b = bloc_arch(s)
        s = s[:a] + COUCHES.sub(ligne_couches(nouvelles_couches), s[a:b]) + s[b:]
    if nouvelles_menaces != menaces:
        a, b = bloc_arch(s)
        ligne = f"    threats: {'true' if nouvelles_menaces else 'false'},"
        s = s[:a] + MENACES.sub(ligne, s[a:b]) + s[b:]

    nnue.write_text(s, encoding="utf-8")
    print(f"{base} : 18 lignes ({source}), médian {critere[0]}, maximal {critere[1]}")
    print(
        f"largeur : {largeur} → {nouvelle_largeur} ; seaux de roi : {seaux} → {nouveaux_seaux}"
        f" ; seaux de sortie : {sorties} → {nouvelles_sorties}"
        f" ; couches : {ecrire_couches(couches)} → {ecrire_couches(nouvelles_couches)}"
        f" ; menaces : {'oui' if menaces else 'non'} → {'oui' if nouvelles_menaces else 'non'}"
    )


if __name__ == "__main__":
    main(sys.argv[1:])
