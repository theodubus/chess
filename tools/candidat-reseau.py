#!/usr/bin/env python3
"""Fait d'un réseau de `reseaux/` le réseau embarqué, pour un candidat.

    python3 tools/candidat-reseau.py <dépôt> <fichier de base> "<doc, une phrase>" [largeur=N] [seaux=N]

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
dispositions que `nnue.rs` définit. Chacune change exactement une ligne, ou
aucune si la valeur est déjà celle en place.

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
    " [largeur=N] [seaux=N]"
)
OPTIONS = ("largeur", "seaux")
ANCRE_DOC = "Le réseau que le binaire embarque"

HIDDEN = re.compile(r"(?m)^pub const HIDDEN: usize = (\d+);$")
DEBUT_ARCH = "pub const ARCH: Arch = Arch {\n"
SEAUX = re.compile(r"(?m)^    king_buckets: (None|Some\(KING_BUCKETS_(\d+)\)),$")
DISPOSITIONS = re.compile(r"(?m)^pub const KING_BUCKETS_(\d+): \[u8; 32\] = \[$")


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


def architecture(s):
    """La largeur et les seaux de roi en place, lus dans `nnue.rs`."""
    largeurs = HIDDEN.findall(s)
    if len(largeurs) != 1:
        echec(f"{len(largeurs)} lignes `pub const HIDDEN: usize = N;` dans nnue.rs, il en faut une")
    a, b = bloc_arch(s)
    seaux = SEAUX.findall(s, a, b)
    if len(seaux) != 1:
        echec(f"{len(seaux)} lignes `king_buckets:` lisibles dans le bloc ARCH, il en faut une")
    ligne, nombre = seaux[0]
    return int(largeurs[0]), (nombre or ligne)


def main(arguments):
    if len(arguments) < 3:
        sys.exit(USAGE)
    depot, base, doc = arguments[:3]
    options = lire_options(arguments[3:])

    nnue = Path(depot) / "engine/src/nnue.rs"
    s = nnue.read_text(encoding="utf-8")
    largeur, seaux = architecture(s)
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

    if not doc.startswith(ANCRE_DOC):
        echec(f"la doc commence par « {ANCRE_DOC} », qui retrouve le bloc au passage suivant")
    if not (Path(depot) / f"reseaux/{base}.bin").is_file():
        echec(f"reseaux/{base}.bin n'existe pas")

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
    if not critere or critere[0] > 15 or critere[1] > 50:
        echec(f"critère non tenu : {critere}")

    # Le bloc de doc et l'include.
    a = s.find(f"/// {ANCRE_DOC}")
    b = s.find("const EMBEDDED: &[u8] = include_bytes!(", a)
    if a < 0 or b < 0:
        echec("le bloc de doc d'EMBEDDED ne se lit pas dans nnue.rs")
    c = s.index("\n", b) + 1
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
    table = debut
    for fen, moteur, bullet in lignes:
        table += f'            ("{fen}", {moteur}, {bullet}),\n'
    table += "        ];\n"
    s = s[:a] + table + s[b + len("        ];\n") :]

    # L'architecture, depuis celle en place : une ligne chacune, ou aucune.
    if nouvelle_largeur != largeur:
        s = HIDDEN.sub(f"pub const HIDDEN: usize = {nouvelle_largeur};", s)
    if nouveaux_seaux != seaux:
        a, b = bloc_arch(s)
        ligne = f"    king_buckets: Some(KING_BUCKETS_{nouveaux_seaux}),"
        s = s[:a] + SEAUX.sub(ligne, s[a:b]) + s[b:]

    nnue.write_text(s, encoding="utf-8")
    print(f"{base} : 18 lignes, médian {critere[0]}, maximal {critere[1]}")
    print(f"largeur : {largeur} → {nouvelle_largeur} ; seaux de roi : {seaux} → {nouveaux_seaux}")


if __name__ == "__main__":
    main(sys.argv[1:])
