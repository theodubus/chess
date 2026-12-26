"""tab.py <sortie de relever.py> : le tableau Markdown des jobs d'un verdict. Refuse un job anormal ou coupé."""
import re,sys
def court(r):
    r=r.replace('(R)','').replace('INTEL','Intel').replace('XEON','Xeon').replace('PLATINUM','Platinum')
    r=re.sub(r' (64|80|96)-Core Processor','',r); return ' '.join(r.split())
print("| run | runner | n/s, profondeur en 250 ms | avertissements | Ptnml | Elo |\n|---|---|---|---|---|---|")
for l in open(sys.argv[1]):
    m=re.match(r"(\d+) (.*?) \| (\d+) n/s \| prof (\d+) \| parties (\d+) \| anomalies (\d+) \| avert\. (.*) \| ([\d,]+) \| Elo (\S+) \+/- (\S+)",l)
    if not m: continue
    i,r,n,p,g,a,av,v,e,d=m.groups()
    assert g=='1400' and a=='0',l
    if av!='aucun':
        o=[]
        for x in av.split(' ; '):
            x=x.strip(); k=re.match(r'(\d+) Warning; PV continues after fifty-move rule \| (\w+)',x); assert k,x
            o.append(f"{k[1]} {k[2]}")
        av=', '.join(o)
    n=f"{int(n):,}".replace(',',' ')
    e=float(e); print(f"| {i} | {court(r)} | {n}, {p} | {av} | {v} | {('+' if e>=0 else '−')+format(abs(e),'.2f').replace('.',',')} ± {d.replace('.',',')} |")
