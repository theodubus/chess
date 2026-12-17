#!/usr/bin/env python3
"""Requantifie la première couche dense d'un réseau multicouche en `i16` à × 512.

    python3 tools/requantifier-couche-dense.py <raw.bin> <quantised.bin> <sortie.bin>

ADR-0048 : la première couche dense d'un réseau multicouche se stocke en
`i16` à `QL1` = 512, et non plus en `i8` à × 64 comme dans l'exemple de
bullet (`examples/progression/4_multi_layer.rs`, commit `10e7e82`), dont le
pas faisait refuser n10r16h512l par la confrontation (J-2026-12-17-K). Un
réseau entraîné à l'ancien format se requantifie ici SANS réentraîner, depuis
les deux fichiers que bullet écrit à chaque point de sauvegarde :

- `raw.bin`, les poids flottants de chaque entrée du format de sauvegarde, par
  identifiant, SANS ses transformations (`save_unquantised`,
  `bullet_lib/src/value/save.rs`) : `l0w`, `l0b`, `l1w`, `l1b`, `l2w`,
  `l2b`, `l3w`, `l3b`, chacun en colonnes, `l0f` absent ;
- `quantised.bin`, le fichier que le moteur lisait : l'accumulateur en `i16`
  (le factoriseur déjà ajouté), la première couche en `i8`, le reste en `f32`.

La sortie : l'accumulateur de `quantised.bin` au bit près, puis
`round(512 × l1w)` transposé en `i16`, puis les flottants de `quantised.bin`
au bit près, puis le bourrage de bullet (`b"bullet"` répété jusqu'au multiple
de 64, `to_quantised_buffer`). C'est, octet pour octet, ce que
`tools/nnue-train` écrit au nouveau format pour les mêmes poids :
`QuantTarget::quantise` de bullet calcule `f64(q) × f64(x)`, l'arrondit à
l'écart de zéro (`f64::round`), et refuse ce qui ne tient pas dans le type.

Avant d'écrire, le script vérifie que les deux fichiers sont le même réseau :
la couche `i8` de `quantised.bin` est exactement `round(64 × l1w)` transposé,
les biais de l'accumulateur `round(255 × l0b)`, et chaque flottant de
`quantised.bin` celui de `raw.bin`, transposé où bullet transpose. Il refuse
un poids au-delà de ±1 024 (`2 × QL1`), la borne que le moteur pose au
chargement. Des refus explicites, pas des `assert`, que `python3 -O` sauterait.

L'architecture est celle de n10r16h512l (séance C5) : 768 entrées × 16 seaux
de roi → 512, huit seaux de sortie, couches denses 16 et 32. Une autre se
donne par `clé=valeur` après les trois chemins : `seaux=`, `largeur=`,
`sorties=`, `l1=`, `l2=`.
"""
import math
import struct
import sys

INPUTS = 768
QA = 255
OLD_QL1 = 64
NEW_QL1 = 512
MAX_WEIGHT = 2 * NEW_QL1
DEFAULTS = {"seaux": 16, "largeur": 512, "sorties": 8, "l1": 16, "l2": 32}
USAGE = (
    "usage : requantifier-couche-dense.py <raw.bin> <quantised.bin> <sortie.bin>"
    " [seaux=N] [largeur=N] [sorties=N] [l1=N] [l2=N]"
)


def fail(message):
    """Refuse, avant toute écriture."""
    sys.exit(f"requantifier-couche-dense : {message} — rien n'est écrit")


def round_away(value):
    """`f64::round` de Rust : à l'écart de zéro sur les demis. `value` est un
    produit exact d'un `f32` par une puissance de deux, si bien que
    `abs(value) + 0.5` ne s'arrondit jamais au point de changer l'entier."""
    rounded = math.floor(abs(value) + 0.5)
    return -rounded if value < 0 else rounded


def padded(size):
    return -(-size // 64) * 64


def parse_options(arguments):
    options = dict(DEFAULTS)
    seen = set()
    for argument in arguments:
        key, equal, value = argument.partition("=")
        if not equal or key not in DEFAULTS:
            fail(f"« {argument} » n'est pas une option connue ({', '.join(DEFAULTS)})")
        if key in seen:
            fail(f"« {key} » donnée deux fois")
        if not value.isdigit() or int(value) == 0:
            fail(f"« {argument} » : un entier positif")
        seen.add(key)
        options[key] = int(value)
    return options


def main(argv):
    if len(argv) < 3:
        sys.exit(USAGE)
    raw_path, quantised_path, output_path = argv[:3]
    options = parse_options(argv[3:])
    buckets, hidden = options["seaux"], options["largeur"]
    outputs, n1, n2 = options["sorties"], options["l1"], options["l2"]

    raw = open(raw_path, "rb").read()
    quantised = open(quantised_path, "rb").read()

    # raw.bin, dans l'ordre du format de sauvegarde, chaque matrice en
    # colonnes, comme bullet la tient.
    counts = [
        ("l0w", buckets * INPUTS * hidden),
        ("l0b", hidden),
        ("l1w", hidden * outputs * n1),
        ("l1b", outputs * n1),
        ("l2w", n1 * outputs * n2),
        ("l2b", outputs * n2),
        ("l3w", n2 * outputs),
        ("l3b", outputs),
    ]
    if len(raw) != 4 * sum(n for _, n in counts):
        fail(f"{raw_path} : {len(raw)} octets, l'architecture en attend {4 * sum(n for _, n in counts)}")
    floats = {}
    at = 0
    for name, n in counts:
        if name != "l0w":
            floats[name] = struct.unpack_from(f"<{n}f", raw, at)
        at += 4 * n

    # quantised.bin, à l'ancien format : `i8` à × 64.
    accumulator = 2 * (buckets * INPUTS * hidden + hidden)
    first = outputs * n1 * hidden
    tail = 4 * (outputs * n1 + outputs * n2 * n1 + 2 * outputs * n2 + outputs)
    old_size = padded(accumulator + first + tail)
    if len(quantised) != old_size:
        fail(f"{quantised_path} : {len(quantised)} octets, l'ancien format en attend {old_size}")

    # La couche de bullet en colonnes : le poids de la sortie `row` (seau ×
    # l1 + sortie) pour l'unité `unit` est `l1w[outputs × l1 × unit + row]` ;
    # le fichier la range transposée, ligne de sortie par ligne de sortie.
    rows = outputs * n1
    l1w = floats["l1w"]
    transposed = [l1w[rows * unit + row] for row in range(rows) for unit in range(hidden)]

    old = struct.unpack_from(f"<{first}b", quantised, accumulator)
    mismatched = sum(1 for o, w in zip(old, transposed) if o != round_away(OLD_QL1 * w))
    if mismatched:
        fail(f"{mismatched} poids `i8` de {quantised_path} ne sont pas round(64 × l1w) de {raw_path} : deux réseaux différents")
    biases = struct.unpack_from(f"<{hidden}h", quantised, 2 * buckets * INPUTS * hidden)
    if any(b != round_away(QA * x) for b, x in zip(biases, floats["l0b"])):
        fail(f"les biais de l'accumulateur de {quantised_path} ne sont pas round(255 × l0b)")

    def transpose(values, rows, cols):
        return [values[rows * col + row] for row in range(rows) for col in range(cols)]

    expected_tail = (
        list(floats["l1b"])
        + transpose(floats["l2w"], outputs * n2, n1)
        + list(floats["l2b"])
        + transpose(floats["l3w"], outputs, n2)
        + list(floats["l3b"])
    )
    tail_bytes = quantised[accumulator + first : accumulator + first + tail]
    if tail_bytes != struct.pack(f"<{len(expected_tail)}f", *expected_tail):
        fail(f"les flottants de {quantised_path} ne sont pas ceux de {raw_path}")

    weights = [round_away(NEW_QL1 * w) for w in transposed]
    worst = max(abs(w) for w in weights)
    if worst > MAX_WEIGHT:
        fail(f"un poids vaut {worst} à × {NEW_QL1}, au-delà des ±{MAX_WEIGHT} que le moteur admet")

    body = quantised[:accumulator] + struct.pack(f"<{first}h", *weights) + tail_bytes
    pattern = b"bullet"
    padding = bytes(pattern[i % len(pattern)] for i in range((-len(body)) % 64))
    output = body + padding
    with open(output_path, "wb") as handle:
        handle.write(output)

    changed = sum(1 for o, w in zip(old, weights) if 8 * o != w)
    print(f"{output_path} : {len(output)} octets ({len(quantised)} avant)")
    print(f"  accumulateur et flottants : ceux de {quantised_path}, au bit près")
    print(f"  première couche : {first} poids en i16 à × {NEW_QL1}, |w| ≤ {worst} ; {changed} ne sont pas 8 × l'ancien")


if __name__ == "__main__":
    main(sys.argv[1:])
