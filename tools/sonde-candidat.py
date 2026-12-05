#!/usr/bin/env python3
"""SONDE DE T-0042 — le lecteur de `tools/attic/t0042-sonde-syzygy.patch`.

    python3 tools/sonde-candidat.py <journal -debug all> <binaire> [<tables>]

Le binaire de mesure imprime après chaque recherche une ligne
`info string sonde-tb …` (la racine, les sondages des tables, leur temps).
Ce lecteur, que `match.yml` lance quand la sonde est demandée et que l'arbre
du candidat le porte, en tire :

1. sur le journal du match (cutechess `-debug all`, une partie à la fois,
   deux moteurs nommés `candidat` et `reference`) : la part des parties qui
   entrent dans les tables, la part des coups joués racine dans les tables,
   la part des recherches du candidat qui sondent, les sondages par recherche,
   les `tbhits` par seconde, le coût d'un sondage et la part du temps passée à
   sonder, par profondeur restante ; la quiescence sondable ;
2. le rejeu des parties qui approchent les tables, avec et sans tables, à
   profondeur fixe, la table de transposition gardée d'un coup à l'autre et
   `ucinewgame` entre deux parties : les nœuds, les sondages, et la part des
   positions qui sondent où le coup rendu change.

Sans dossier de tables, seul le premier volet tourne. Le rejeu s'arrête de
lui-même après SONDE_REJEU_MINUTES minutes (150 par défaut) et le dit.
"""
import os
import re
import statistics as st
import subprocess
import sys
import time

LIGNE = re.compile(r'^(\d+) ([<>])(\w+)\((\d+)\): (.*)$')
FINI = re.compile(r'^Finished game (\d+) \((\w+) vs (\w+)\): (1-0|0-1|1/2-1/2|\*) \{([^}]*)\}')
MOTEURS = ('candidat', 'reference')
TRANCHES = ['1', '2', '3', '4', '5-6', '7-9', '10-14', '15+']
MAX_PIECES = 5


def entiers(texte):
    return [int(x) for x in texte.split(',') if x]


def lire_sonde(msg):
    """La ligne `info string sonde-tb …` en dictionnaire."""
    d = {}
    for mot in msg.split()[3:]:
        if '=' in mot:
            k, v = mot.split('=', 1)
            d[k] = v
    for k in ('pieces', 'horloge', 'roque', 'tables', 'sondages', 'succes', 'ns',
              'coupures', 'qs', 'qsracines', 'racinens', 'coupdetable', 'gardens', 'garde'):
        d[k] = int(d.get(k, 0))
    for k in ('prof', 'profns', 'parpieces'):
        d[k] = entiers(d.get(k, ''))
    return d


def lire_journal(chemin):
    parties = {}     # moteur -> numéro de partie, compté aux ucinewgame
    encours = {}     # (moteur, id) -> recherche en cours
    position = {}    # (moteur, id) -> dernière commande position
    recherches = []
    resultats = {}   # partie -> (blancs, noirs, résultat, raison)
    for brut in open(chemin, errors='replace'):
        brut = brut.rstrip('\n')
        f = FINI.match(brut)
        if f:
            resultats[int(f[1])] = (f[2], f[3], f[4], f[5])
            continue
        m = LIGNE.match(brut)
        if not m or m[3] not in MOTEURS:
            continue
        t, sens, moteur, cle, msg = int(m[1]), m[2], m[3], (m[3], m[4]), m[5]
        if sens == '>':
            if msg == 'ucinewgame':
                parties[moteur] = parties.get(moteur, 0) + 1
            elif msg.startswith('position'):
                position[cle] = msg
            elif msg.startswith('go'):
                encours[cle] = dict(moteur=moteur, partie=parties.get(moteur, 0), t0=t,
                                    prof=0, noeuds=0, temps=0, tbhits=0, sonde=None,
                                    position=position.get(cle, ''))
        elif cle in encours:
            r = encours[cle]
            if msg.startswith('info string sonde-tb'):
                r['sonde'] = lire_sonde(msg)
            elif msg.startswith('info') and ' depth ' in msg and ' nodes ' in msg:
                t_ = msg.split()
                for champ, cle_r in (('depth', 'prof'), ('nodes', 'noeuds'),
                                     ('time', 'temps'), ('tbhits', 'tbhits')):
                    if champ in t_:
                        r[cle_r] = int(t_[t_.index(champ) + 1])
            elif msg.startswith('bestmove'):
                encours.pop(cle)
                r['mur'] = t - r['t0']
                r['coup'] = msg.split()[1] if len(msg.split()) > 1 else '0000'
                recherches.append(r)
    return recherches, resultats


def pc(a, b):
    return f"{100 * a / b:.1f} %" if b else "—"


def tranche_pieces(n):
    if n <= 5:
        return '≤5'
    if n <= 7:
        return '6-7'
    if n <= 9:
        return '8-9'
    if n <= 12:
        return '10-12'
    return '13+'


def volet_match(recherches, resultats):
    sondees = [r for r in recherches if r['sonde'] is not None]
    if not sondees:
        print("refus : aucune ligne sonde-tb — le binaire n'est pas celui de la rustine")
        return set()
    parties = sorted({r['partie'] for r in sondees})
    cand = [r for r in sondees if r['moteur'] == 'candidat']
    ref = [r for r in sondees if r['moteur'] == 'reference']
    tables = any(r['sonde']['tables'] for r in cand)
    print(f"{len(parties)} parties, {len(sondees)} recherches "
          f"({len(cand)} du candidat, {len(ref)} de la référence) ; "
          f"tables chez le candidat : {'oui' if tables else 'non'}")

    def dans_tables(r, horloge_nulle):
        s = r['sonde']
        return (s['pieces'] <= MAX_PIECES and s['roque'] == 0
                and (s['horloge'] == 0 or not horloge_nulle))

    def sonde(r):
        s = r['sonde']
        return s['sondages'] > 0 or s['racine'] != '-'

    par_partie = {g: [r for r in sondees if r['partie'] == g] for g in parties}
    entre = {g for g, R in par_partie.items() if any(dans_tables(r, True) for r in R)}
    atteint = {g for g, R in par_partie.items() if any(dans_tables(r, False) for r in R)}
    cand_sonde = {g for g, R in par_partie.items()
                  if any(r['moteur'] == 'candidat' and sonde(r) for r in R)}
    proches = {g for g, R in par_partie.items() if any(r['sonde']['pieces'] <= 7 for r in R)}
    print()
    print("## Les parties")
    print(f"entrent dans les tables (≤ {MAX_PIECES} pièces, horloge nulle, sans roque) : "
          f"{len(entre)} / {len(parties)} = {pc(len(entre), len(parties))}")
    print(f"atteignent ≤ {MAX_PIECES} pièces, horloge quelconque : "
          f"{len(atteint)} / {len(parties)} = {pc(len(atteint), len(parties))}")
    print(f"atteignent ≤ 7 pièces : {len(proches)} / {len(parties)} = {pc(len(proches), len(parties))}")
    print(f"le candidat y sonde au moins une fois : "
          f"{len(cand_sonde)} / {len(parties)} = {pc(len(cand_sonde), len(parties))}")

    # Les résultats, du point de vue du candidat, selon qu'il a sondé.
    def score(g):
        if g not in resultats:
            return None
        blancs, noirs, res, _ = resultats[g]
        pts = {'1-0': 1.0, '0-1': 0.0, '1/2-1/2': 0.5}.get(res)
        if pts is None:
            return None
        return pts if blancs == 'candidat' else 1 - pts
    for nom, G in (("où le candidat sonde", cand_sonde),
                   ("où il ne sonde pas", set(parties) - cand_sonde)):
        S = [score(g) for g in G if score(g) is not None]
        if S:
            print(f"score du candidat dans les parties {nom} : {sum(S):.1f} / {len(S)} "
                  f"= {pc(sum(S), len(S))}")
    fins = {}
    for g in parties:
        if g in resultats:
            raison = re.sub(r'^(White|Black) ', '', resultats[g][3])
            fins[raison] = fins.get(raison, 0) + 1
    print("fins de partie : " + " ; ".join(f"{k} {v}" for k, v in sorted(fins.items(), key=lambda kv: -kv[1])))
    fins_t = {}
    for g in entre:
        if g in resultats:
            raison = re.sub(r'^(White|Black) ', '', resultats[g][3])
            fins_t[raison] = fins_t.get(raison, 0) + 1
    if fins_t:
        print("fins des parties qui entrent dans les tables : "
              + " ; ".join(f"{k} {v}" for k, v in sorted(fins_t.items(), key=lambda kv: -kv[1])))

    print()
    print("## Les coups joués")
    for nom, R in (("tous", sondees), ("du candidat", cand)):
        n = sum(dans_tables(r, False) for r in R)
        print(f"racine dans les tables ({nom}) : {n} / {len(R)} = {pc(n, len(R))}")
    racine = [r for r in cand if r['sonde']['racine'] != '-']
    print(f"racine sondée chez le candidat : {len(racine)} ; coup de table joué sans chercher : "
          f"{sum(r['sonde']['coupdetable'] for r in racine)} ; garde qui remplace le coup : "
          f"{sum(r['sonde']['garde'] for r in racine)}")
    if racine:
        print(f"temps du sondage de la racine (DTZ), médiane : "
              f"{st.median(r['sonde']['racinens'] for r in racine) / 1000:.0f} µs ; "
              f"de la garde : {st.median(r['sonde']['gardens'] for r in racine) / 1000:.0f} µs")

    print()
    print("## Les recherches du candidat")
    qui = [r for r in cand if r['sonde']['sondages'] > 0]
    hors = [r for r in qui if r['sonde']['racine'] == '-']
    print(f"recherches qui sondent : {len(qui)} / {len(cand)} = {pc(len(qui), len(cand))}, "
          f"dont racine hors des tables : {len(hors)} = {pc(len(hors), len(cand))} des recherches")
    parties_hors = {r['partie'] for r in hors}
    print(f"parties où le candidat sonde, racine hors des tables : {len(parties_hors)} / {len(parties)} "
          f"= {pc(len(parties_hors), len(parties))}")
    if qui:
        sd = sorted(r['sonde']['sondages'] for r in qui)
        print(f"sondages par recherche qui sonde : médiane {st.median(sd):.0f}, moyenne {st.mean(sd):.0f}, "
              f"9e décile {sd[int(0.9 * (len(sd) - 1))]}, max {sd[-1]}")
        tot = {k: sum(r['sonde'][k] for r in qui) for k in ('sondages', 'succes', 'ns', 'coupures', 'qs', 'qsracines')}
        mur = sum(r['mur'] for r in qui)            # ms, go -> bestmove
        noeuds = sum(r['noeuds'] for r in qui)
        print(f"succès : {pc(tot['succes'], tot['sondages'])} ; coupures : {pc(tot['coupures'], tot['sondages'])}")
        print(f"sondages réussis (tbhits de la recherche) par seconde : {tot['succes'] * 1000 / mur:.0f}" if mur else "")
        print(f"sondages par nœud : {tot['sondages'] / noeuds:.4f}" if noeuds else "")
        print(f"coût d'un sondage, conversion comprise : {tot['ns'] / tot['sondages'] / 1000:.2f} µs (moyenne)")
        print(f"part du temps passée à sonder, recherches qui sondent : {pc(tot['ns'] / 1e6, mur)}")
        parts = [r['sonde']['ns'] / 1e6 / r['mur'] for r in qui if r['mur'] > 0]
        parts.sort()
        if parts:
            print(f"  par recherche : médiane {100 * st.median(parts):.1f} %, 9e décile "
                  f"{100 * parts[int(0.9 * (len(parts) - 1))]:.1f} %, max {100 * parts[-1]:.1f} %")
        prof = [sum(r['sonde']['prof'][i] for r in qui if len(r['sonde']['prof']) > i) for i in range(8)]
        profns = [sum(r['sonde']['profns'][i] for r in qui if len(r['sonde']['profns']) > i) for i in range(8)]
        print("par profondeur restante : " + " ; ".join(
            f"{TRANCHES[i]} {pc(prof[i], tot['sondages'])} des sondages, {pc(profns[i], tot['ns'])} du temps"
            for i in range(8) if prof[i]))
        pp = [sum(r['sonde']['parpieces'][i] for r in qui if len(r['sonde']['parpieces']) > i) for i in range(8)]
        print("par nombre de pièces : " + " ; ".join(f"{i} : {pc(pp[i], tot['sondages'])}" for i in range(8) if pp[i]))
        print(f"quiescence sondable : {tot['qs']} nœuds ({tot['qs'] / tot['sondages']:.2f} par sondage de la "
              f"recherche), dont {tot['qsracines']} racines de quiescence ({tot['qsracines'] / tot['sondages']:.2f} "
              f"par sondage)")
    # La quiescence sondable des recherches qui ne sondent pas.
    sans = [r for r in cand if r['sonde']['sondages'] == 0]
    q = sum(r['sonde']['qs'] for r in sans)
    if q:
        print(f"quiescence sondable dans les recherches qui ne sondent pas : {q} nœuds, "
              f"{sum(r['sonde']['qsracines'] for r in sans)} racines")

    print()
    print("## Profondeur et n/s par nombre de pièces à la racine, candidat contre référence")
    print(f"{'pièces':>7s} {'coups c.':>9s} {'prof. c.':>9s} {'n/s c.':>10s} {'sonde c.':>9s} "
          f"{'coups r.':>9s} {'prof. r.':>9s} {'n/s r.':>10s}")
    for b in ('≤5', '6-7', '8-9', '10-12', '13+'):
        C = [r for r in cand if tranche_pieces(r['sonde']['pieces']) == b and r['temps'] > 0]
        R = [r for r in ref if tranche_pieces(r['sonde']['pieces']) == b and r['temps'] > 0]
        if not C and not R:
            continue
        def nps(X):
            t = sum(r['temps'] for r in X)
            return f"{sum(r['noeuds'] for r in X) * 1000 / t:.0f}" if t else "—"
        def prof(X):
            return f"{st.mean(r['prof'] for r in X):.2f}" if X else "—"
        part = pc(sum(r['sonde']['ns'] for r in C) / 1e6, sum(r['mur'] for r in C)) if C else "—"
        print(f"{b:>7s} {len(C):9d} {prof(C):>9s} {nps(C):>10s} {part:>9s} {len(R):9d} {prof(R):>9s} {nps(R):>10s}")
    return cand_sonde | proches


def lire_coups(position):
    t = position.split()
    if len(t) < 2:
        return None
    if t[1] == 'startpos':
        fen, reste = None, t[2:]
    elif t[1] == 'fen':
        fen, reste = ' '.join(t[2:8]), t[8:]
    else:
        return None
    coups = reste[1:] if reste and reste[0] == 'moves' else []
    return fen, coups


def passe(binaire, tables, parties, profondeur, echeance):
    p = subprocess.Popen([binaire], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                         text=True, bufsize=1)

    def envoie(s):
        p.stdin.write(s + "\n")
        p.stdin.flush()

    def attend(prefixe):
        r = dict(noeuds=0, sonde=None, coup=None)
        while True:
            ligne = p.stdout.readline()
            if not ligne:
                raise RuntimeError(f"{binaire} s'est tu")
            if ligne.startswith('info string sonde-tb'):
                r['sonde'] = lire_sonde(ligne)
            elif ligne.startswith('info') and ' nodes ' in ligne:
                t = ligne.split()
                r['noeuds'] = int(t[t.index('nodes') + 1])
            if ligne.startswith(prefixe):
                if prefixe == 'bestmove':
                    r['coup'] = ligne.split()[1]
                return r

    envoie('uci')
    attend('uciok')
    if tables:
        envoie(f'setoption name SyzygyPath value {tables}')
    resultats = []
    complet = True
    for g, (fen, coups) in parties:
        if time.monotonic() > echeance:
            complet = False
            break
        envoie('ucinewgame')
        envoie('isready')
        attend('readyok')
        base = f"position fen {fen}" if fen else "position startpos"
        for i in range(len(coups) + 1):
            envoie(base + (" moves " + " ".join(coups[:i]) if i else ""))
            t0 = time.perf_counter()
            envoie(f"go depth {profondeur}")
            r = attend('bestmove')
            r['mur'] = time.perf_counter() - t0
            r['cle'] = (g, i)
            resultats.append(r)
    envoie('quit')
    p.wait()
    return resultats, complet


def volet_rejeu(recherches, choisies, binaire, tables):
    parties = {}
    for r in recherches:
        if r['partie'] in choisies and r['position']:
            lu = lire_coups(r['position'])
            if lu and (r['partie'] not in parties or len(lu[1]) > len(parties[r['partie']][1])):
                parties[r['partie']] = lu
    parties = sorted(parties.items())
    print()
    print("## Le rejeu, avec et sans tables")
    if not parties:
        print("aucune partie n'approche les tables : rien à rejouer")
        return
    minutes = float(os.environ.get('SONDE_REJEU_MINUTES', '150'))
    echeance = time.monotonic() + 60 * minutes
    print(f"{len(parties)} parties rejouées (celles où le candidat sonde ou qui atteignent ≤ 7 pièces), "
          f"{sum(len(c) + 1 for _, (_, c) in parties)} positions ; échéance {minutes:.0f} min")
    for profondeur in (10, 12):
        sans, ok1 = passe(binaire, None, parties, profondeur, echeance)
        avec, ok2 = passe(binaire, tables, parties, profondeur, echeance)
        n = min(len(sans), len(avec))
        sans, avec = sans[:n], avec[:n]
        if not ok1 or not ok2:
            print(f"profondeur {profondeur} : ÉCHÉANCE atteinte, {n} positions seulement")
        if not n:
            continue
        assert all(a['cle'] == b['cle'] for a, b in zip(sans, avec))
        racine = [i for i in range(n) if avec[i]['sonde'] and avec[i]['sonde']['racine'] != '-']
        sonde = [i for i in range(n) if avec[i]['sonde'] and avec[i]['sonde']['racine'] == '-'
                 and avec[i]['sonde']['sondages'] > 0]
        ensemble = set(sonde) | set(racine)
        autres = [i for i in range(n) if i not in ensemble]
        change = sum(sans[i]['coup'] != avec[i]['coup'] for i in sonde)
        diverge = sum(sans[i]['noeuds'] != avec[i]['noeuds'] for i in autres)
        ch_autres = sum(sans[i]['coup'] != avec[i]['coup'] for i in autres)
        ch_racine = sum(sans[i]['coup'] != avec[i]['coup'] for i in racine)
        table = sum(avec[i]['sonde']['coupdetable'] for i in racine)
        print(f"profondeur {profondeur} : {n} positions ; racine dans les tables {len(racine)} "
              f"(coup de table sans chercher {table}, coup changé {ch_racine}) ; racine hors des tables "
              f"mais la recherche sonde {len(sonde)} ({pc(len(sonde), n)})")
        if sonde:
            na = sum(sans[i]['noeuds'] for i in sonde)
            nb = sum(avec[i]['noeuds'] for i in sonde)
            ta = sum(sans[i]['mur'] for i in sonde)
            tb = sum(avec[i]['mur'] for i in sonde)
            sd = sum(avec[i]['sonde']['sondages'] for i in sonde)
            su = sum(avec[i]['sonde']['succes'] for i in sonde)
            ns = sum(avec[i]['sonde']['ns'] for i in sonde)
            med = st.median(avec[i]['sonde']['sondages'] for i in sonde)
            print(f"  racine hors des tables, la recherche sonde : nœuds avec / sans {nb / na:.3f}, temps avec / sans {tb / ta:.3f} ; "
                  f"coup changé {change} / {len(sonde)} = {pc(change, len(sonde))}")
            print(f"  sondages par recherche : médiane {med:.0f}, moyenne {sd / len(sonde):.0f} ; "
                  f"par nœud {sd / nb:.4f} ; réussis par seconde {su / tb:.0f}")
            print(f"  coût d'un sondage {ns / sd / 1000:.2f} µs ; part du temps à sonder {pc(ns / 1e9, tb)}")
        print(f"  positions qui ne sondent pas : arbre différent {diverge} / {len(autres)} "
              f"(la table de transposition héritée), coup changé {ch_autres}")


def main():
    if len(sys.argv) < 3:
        print(__doc__)
        sys.exit(2)
    journal, binaire = sys.argv[1], sys.argv[2]
    tables = sys.argv[3] if len(sys.argv) > 3 and sys.argv[3] else None
    recherches, resultats = lire_journal(journal)
    choisies = volet_match(recherches, resultats)
    if tables:
        volet_rejeu(recherches, choisies, binaire, tables)


main()
