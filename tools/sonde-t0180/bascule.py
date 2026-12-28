"""bascule.py <raison> : fait dire à la colonne « s'applique sur `main` ? » de l'attic ce que `git apply --check` rend sur l'arbre du moment."""
import re,subprocess,sys
p='tools/attic/README.md'; L=open(p).read().split('\n'); raison=sys.argv[1]; n=0
for k,l in enumerate(L):
    m=re.match(r'\| `([\w.\-]+\.patch)` \|',l)
    if not m or '`git apply --check` : **' not in l: continue
    ok=subprocess.run(['git','apply','--check','tools/attic/'+m[1]],capture_output=True).returncode==0
    a=re.search(r'`git apply --check` : \*\*(oui|non)\*\*',l)[1]
    if (a=='oui')==ok: continue
    i=l.index('`git apply --check` : **'); n+=1
    L[k]=l[:i]+('`git apply --check` : **oui**, sur `main` |' if ok else f'`git apply --check` : **non** — {raison} |'); print(m[1],a,'→','oui' if ok else 'non')
open(p,'w').write('\n'.join(L)); print(n)
