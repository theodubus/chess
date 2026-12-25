"""postes.py <binaire avec lignes> <perf.data> : la part de chaque poste dans le temps, chaque échantillon rangé par sa pile de fonctions en ligne."""
import collections, re, subprocess, sys
binaire, data = sys.argv[1:3]
PERF = "/usr/lib/linux-tools-6.8.0-163/perf"
REGLES = [  # la première règle dont le motif est dans une fonction de la pile gagne, de la plus précise à la plus large
    ("réseau : sortie", r"Network::evaluate|nnue::(avx2::)?dot"),
    ("réseau : reprise du roi", r"refresh_side|RefreshCache|Network::refresh"),
    ("réseau : mise à jour", r"apply_move|update_side|nnue::changes|nnue::bucketed|nnue::"),
    ("table", r"tt::|TranspositionTable|prefetch"),
    ("échange statique", r"see::"),
    ("plateau : jouer un coup", r"play_unchecked|cozy_chess::board::Board::play|set_checkers|null_move|xor_square"),
    ("génération des coups", r"generate_moves|movegen|add_all_legals|add_slider|add_pawn|add_knight|add_king|is_legal|cozy_chess"),
    ("répétitions", r"repetition|is_repeat|Position::"),
    ("ordre : notes et tri", r"MovePicker|stage_moves|score_move|quiet_score|capture_score|pick|sort|histor|continuation|Histories"),
    ("évaluation faite main", r"eval::"),
    ("recherche, le reste", r"shallowred"),
]
brut = subprocess.run([PERF, "script", "-i", data, "-F", "ip,dso", "--show-mmap-events"], capture_output=True, text=True).stdout
base = None; ips = collections.Counter(); hors = collections.Counter()
nom = binaire.rsplit("/", 1)[-1]
for l in brut.splitlines():
    m = re.search(r"PERF_RECORD_MMAP2?.*\[0x([0-9a-f]+)\(0x([0-9a-f]+)\) @ (0x[0-9a-f]+|0).*: r-xp (\S+)", l)
    if m:
        if m[4].endswith("/" + nom): base = (int(m[1], 16), int(m[1], 16) + int(m[2], 16), int(m[3], 0))
        continue
    m = re.match(r"\s*([0-9a-f]+)\s+\((.*?)\)", l)
    if m:
        if m[2].endswith("/" + nom): ips[int(m[1], 16)] += 1
        else: hors[m[2].rsplit("/", 1)[-1]] += 1
# Du décalage dans le fichier à l'adresse virtuelle, par les segments ELF.
seg = [(int(a[1], 16), int(a[2], 16), int(a[4], 16)) for a in (l.split() for l in subprocess.run(["readelf", "-lW", binaire], capture_output=True, text=True).stdout.splitlines()) if a[:1] == ["LOAD"]]
def vaddr(ip):
    off = ip - base[0] + base[2]
    return next(v + off - o for o, v, t in seg if o <= off < o + t)
liste = list(ips); sortie = subprocess.run(["addr2line", "-e", binaire, "-a", "-i", "-f", "-C"], input="\n".join(hex(vaddr(i)) for i in liste), capture_output=True, text=True).stdout
piles, cour = [], None
for l in sortie.splitlines():
    if re.fullmatch(r"0x[0-9a-f]+", l): cour = []; piles.append(cour)
    elif cour is not None: cour.append(l)
total = sum(ips.values()) + sum(hors.values()); parts = collections.Counter(); reste = collections.Counter(); detail = collections.defaultdict(collections.Counter)
for ip, pile in zip(liste, piles):
    fonctions = pile[0::2]
    for poste, motif in REGLES:
        f = next((f for f in fonctions if re.search(motif, f)), None)
        if f: parts[poste] += ips[ip]; detail[poste][re.sub(r"<.*?>|::h[0-9a-f]{16}", "", f) + " " + pile[1].rsplit("/", 1)[-1]] += ips[ip]; break
    else: parts["autre"] += ips[ip]; reste[fonctions[0] if fonctions else "?"] += ips[ip]
for n, k in hors.items(): parts["hors du binaire : " + n] += k
print(total, "échantillons")
for p, k in parts.most_common(): print(f"{100*k/total:6.2f} %  {p}")
if "--detail" in sys.argv:
    for p in detail: print("##", p); [print(f"   {100*k/total:5.2f} % {f}") for f, k in detail[p].most_common(8)]
    print("## autre", reste.most_common(8))
