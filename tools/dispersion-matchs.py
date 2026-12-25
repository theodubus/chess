"""La dispersion des jobs d'un même match : l'écart propre à chaque job (F-0022).

    python3 tools/dispersion-matchs.py relever [sortie.tsv]
    python3 tools/dispersion-matchs.py analyser releve.tsv [groupes.tsv]

`relever` lit par `gh api` chaque run réussi de `match.yml` : son titre, son
runner, son étalonnage et la dernière ligne `Ptnml` de son journal, que GitHub
garde quatre-vingt-dix jours. Un run d'avant le 30 sept. 2026 s'appelle
« Match » tout court : son titre se refait depuis le résumé de son journal. Un
SPRT se marque : sa longueur dépend de son score.

`analyser` groupe les jobs de même titre — le même candidat, la même
référence, la même cadence. Il écarte, et compte, les SPRT et les matchs de
moins de trois cents parties. Il écrit dans `groupes.tsv` une ligne par groupe,
son χ², son p, et si `tools/mettre-en-commun.sh` l'aurait refusé, puis
confronte la dispersion à celle que les parties expliquent :

- le rapport Σχ² / Σddl, qui vaut 1 si les jobs d'un groupe ne diffèrent que
  par le hasard de leurs parties ;
- τ, l'écart-type propre au job en Elo, tel que l'espérance de Σχ² retombe sur
  l'observé (DerSimonian et Laird) : c'est le `TAU` de
  `tools/mettre-en-commun.sh` ;
- la part qu'explique le modèle du runner.

Les intervalles se rééchantillonnent par groupe, au tirage seedé.
"""
import collections
import concurrent.futures
import json
import math
import random
import re
import subprocess
import sys

DEPOT = "repos/theodubus/chess/actions"


def api(chemin):
    for _ in range(4):
        r = subprocess.run(["gh", "api", chemin], capture_output=True, text=True)
        if r.returncode == 0:
            return r.stdout
    raise RuntimeError(f"gh api {chemin} : {r.stderr.strip()}")


def relever_run(run):
    jobs = json.loads(api(f"{DEPOT}/runs/{run['id']}/jobs?per_page=100"))["jobs"]
    lignes = []
    # Sauf celui qui relance la file, sans parties : `match.yml`, job `relance`.
    for job in (j for j in jobs if j["conclusion"] == "success" and j["name"] != "Relancer la file"):
        try:
            journal = api(f"{DEPOT}/jobs/{job['id']}/logs")
        except RuntimeError:
            continue  # journal expiré
        dernier = lambda motif: (re.findall(motif, journal) or ["?"])[-1].strip()
        titre = run["display_title"]
        if " contre " not in titre:
            champ = lambda nom: dernier(rf"Z \| {nom} \| `?([^`|\n]+)`?")
            sha = lambda nom: dernier(rf"Z \| {nom} \| `[^`]*` → `([0-9a-f]{{40}})`")
            titre = (f"Match {sha('candidat')} contre {sha('référence')} — {champ('cadence')}, "
                     f"sonde {champ('sonde')}, ponder {champ('ponder')}, titre refait du journal")
        if "LLR: " in journal:
            titre += ", SPRT"
        lignes.append([run["id"], run["run_started_at"], titre,
                       dernier(r"Ptnml\(0-2\): \[([\d, ]+)\]").replace(" ", ""),
                       dernier(r"par cœur — ([^|\n]+?) *\|"),
                       dernier(r"nœuds/s au bench\*\* \| \*\*(\d+)")])
    return lignes


def relever(sortie):
    runs, page = [], 1
    while lot := json.loads(api(f"{DEPOT}/workflows/match.yml/runs?per_page=100&page={page}"))["workflow_runs"]:
        runs += [r for r in lot if r["conclusion"] == "success"]
        page += 1
    with concurrent.futures.ThreadPoolExecutor(10) as fils, open(sortie, "w", encoding="utf-8") as f:
        for lignes in fils.map(relever_run, runs):
            for ligne in lignes:
                f.write("\t".join(map(str, ligne)) + "\n")


def score(ptnml):
    """Le score moyen, la variance de cette moyenne, et l'Elo avec son erreur."""
    n = sum(ptnml)
    m = sum(i / 4 * x for i, x in enumerate(ptnml)) / n
    v = sum(x * (i / 4 - m) ** 2 for i, x in enumerate(ptnml)) / n / n
    return -400 * math.log10(1 / m - 1), math.sqrt(v) * 400 / math.log(10) / (m * (1 - m))


def chi2(jobs):
    e = [score(j["ptnml"]) for j in jobs]
    w = [1 / s**2 for _, s in e]
    m = sum(a * x for a, (x, _) in zip(w, e)) / sum(w)
    return sum(a * (x - m) ** 2 for a, (x, _) in zip(w, e)), len(jobs) - 1, sum(w) - sum(a * a for a in w) / sum(w)


def survie(x, ddl):
    """P(χ² > x) : la gamma incomplète régularisée, série ou fraction continue."""
    a, x = ddl / 2, x / 2
    if x <= 0:
        return 1.0
    facteur = math.exp(-x + a * math.log(x) - math.lgamma(a))
    if x < a + 1:
        terme = somme = 1 / a
        k = a
        while terme > somme * 1e-14:
            k += 1
            terme *= x / k
            somme += terme
        return 1 - somme * facteur
    b, c = x + 1 - a, 1e300
    d = h = 1 / b
    for i in range(1, 5000):
        an = -i * (i - a)
        b += 2
        d = 1 / (an * d + b)
        c = b + an / c
        h *= d * c
        if abs(d * c - 1) < 1e-14:
            break
    return h * facteur


def tau(resumes):
    t2 = (sum(q for q, _, _ in resumes) - sum(k for _, k, _ in resumes)) / sum(c for _, _, c in resumes)
    return math.copysign(math.sqrt(abs(t2)), t2)


def p_etendue(k, z):
    """P(le plus grand |z| des paires de k matchs dépasse z), sous un seul effet :
    l'étendue studentisée, le même calcul que `tools/mettre-en-commun.sh`."""
    phi = lambda x: math.exp(-x * x / 2) / math.sqrt(2 * math.pi)
    grand = lambda x: math.erfc(-x / math.sqrt(2)) / 2
    q, n = z * math.sqrt(2), 3200
    h = 16 / n
    somme = sum((1 if i in (0, n) else 4 if i % 2 else 2) * phi(-8 + i * h) * (grand(-8 + i * h) - grand(-8 + i * h - q)) ** (k - 1)
                for i in range(n + 1))
    return 1 - k * somme * h / 3


def plus_grand_z(jobs):
    e = [score(j["ptnml"]) for j in jobs]
    return max(abs(a - b) / math.hypot(s, r) for i, (a, s) in enumerate(e) for b, r in e[:i])


def analyser(releve, sortie=None):
    groupes, courts, sprt = collections.defaultdict(list), 0, 0
    for ligne in open(releve, encoding="utf-8"):
        run, debut, titre, ptnml, cpu, nps = ligne.rstrip("\n").split("\t")
        comptes = [int(x) for x in ptnml.split(",")] if ptnml != "?" else [0]
        if titre.endswith(", SPRT"):
            sprt += 1
        elif sum(comptes) < 150:
            courts += 1
        else:
            groupes[titre].append({"run": run, "debut": debut, "ptnml": comptes, "cpu": cpu})
    seuls = sum(len(g) == 1 for g in groupes.values())
    print(f"écartés : {sprt} SPRT, {courts} matchs de moins de trois cents parties ; {seuls} jobs seuls de leur match")
    groupes = sorted((sorted(g, key=lambda j: j["debut"]) for g in groupes.values() if len(g) > 1), key=lambda g: g[0]["debut"])
    resumes = [chi2(g) for g in groupes]
    seuil, p_script = p_etendue(2, 2), [p_etendue(len(g), plus_grand_z(g)) for g in groupes]
    if sortie:
        titres = {l.split("\t")[0]: l.split("\t")[2] for l in open(releve, encoding="utf-8")}
        with open(sortie, "w", encoding="utf-8") as f:
            f.write("début\tjobs\tparties\tχ²\tddl\tp\tp_etendue\trefusé\ttitre\n")
            for g, (q, ddl, _), p in zip(groupes, resumes, p_script):
                f.write("\t".join([g[0]["debut"][:16], str(len(g)), str(2 * sum(sum(j["ptnml"]) for j in g)), f"{q:.2f}", str(ddl),
                                   f"{survie(q, ddl):.4f}", f"{p:.4f}", "refusé" if p < seuil else "non", titres[g[0]["run"]]]) + "\n")

    def rapport(r):
        return sum(q for q, _, _ in r) / sum(k for _, k, _ in r)

    q, ddl = sum(r[0] for r in resumes), sum(r[1] for r in resumes)
    tirage = random.Random(1)
    tirages = [tirage.choices(resumes, k=len(resumes)) for _ in range(4000)]
    borne = lambda f: [sorted(map(f, tirages))[i] for i in (100, 3899)]
    print(f"{len(groupes)} groupes, {sum(map(len, groupes))} jobs")
    print("rapport Σχ²/Σddl : %.1f/%d = %.3f, p = %.1e ; à 95 %% de %.2f à %.2f" % (q, ddl, q / ddl, survie(q, ddl), *borne(rapport)))
    print("écart-type propre au job, τ : %.2f Elo ; à 95 %% de %.2f à %.2f" % (tau(resumes), *borne(tau)))
    rares = sum(survie(a, k) < 0.05 for a, k, _ in resumes)
    print(f"groupes dont le p est sous 0,05 : {rares} sur {len(groupes)}, {0.05 * len(groupes):.1f} attendus")
    print(f"refusés par mettre-en-commun.sh : {sum(p < seuil for p in p_script)} sur {len(groupes)}, {seuil * len(groupes):.1f} attendus")
    dixiemes = [sum(min(int(10 * survie(a, k)), 9) == d for a, k, _ in resumes) for d in range(10)]
    print(f"p par dixième, de 0 à 1 : {dixiemes}, {len(groupes) / 10:.1f} attendus chacun")
    dedans, ddl_dedans = 0.0, 0
    for g in groupes:
        modeles = collections.defaultdict(list)
        for job in g:
            modeles[job["cpu"]].append(job)
        for m in modeles.values():
            if len(m) > 1:
                a, k, _ = chi2(m)
                dedans, ddl_dedans = dedans + a, ddl_dedans + k
    print(f"entre jobs du même modèle de runner : {dedans:.1f}/{ddl_dedans} = {dedans / ddl_dedans:.3f}, p = {survie(dedans, ddl_dedans):.3f}")


if __name__ == "__main__":
    if len(sys.argv) >= 2 and sys.argv[1] == "relever":
        relever(sys.argv[2] if len(sys.argv) > 2 else "dispersion-matchs.tsv")
    elif len(sys.argv) in (3, 4) and sys.argv[1] == "analyser":
        analyser(*sys.argv[2:])
    else:
        sys.exit(__doc__)
