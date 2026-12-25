"""entrainer.py <binaire> <corpus> <profondeur> <première> <dernière> : cherche chaque position de ces parties, au réseau, un fil."""
import importlib.util,sys,time
sp=importlib.util.spec_from_file_location("r",__import__("os").path.join(__import__("os").path.dirname(__import__("os").path.abspath(__file__)),"..","rejeu-entrelace.py")); r=importlib.util.module_from_spec(sp); sp.loader.exec_module(r)
b,c,d,a,z=sys.argv[1],r.lire_corpus(sys.argv[2]),sys.argv[3],int(sys.argv[4]),int(sys.argv[5])
m=r.Moteur("e",b); m.dit("setoption name Hash value 64"); m.dit("isready","readyok"); t=time.time(); n=k=0
for fen,coups in c[a:z]:
    m.dit("ucinewgame"); m.dit("isready","readyok"); base=f"position fen {fen}" if fen else "position startpos"
    for i in range(len(coups)):
        m.dit(base+(" moves "+" ".join(coups[:i]) if i else "")); n+=m.dit(f"go depth {d}","bestmove") or 0; k+=1
m.dit("quit"); m.p.wait(); print(k,"positions",n,"noeuds",round(time.time()-t,1),"s, code",m.p.returncode)
