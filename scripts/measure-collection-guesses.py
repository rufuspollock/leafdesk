"""How often could LeafDesk guess a work's collection? Prints totals only; reads the library
and Zotero's database without changing either. Usage: python3 -I scripts/measure-collection-guesses.py [older]
With "older", each work is compared only with works added to Zotero before it.
See docs/plans/2026-12-21-adding-to-the-library.md."""
import glob,re,math,collections,sys,time,os,sqlite3
L=os.path.expanduser('~/.leafdesk/library/')
t0=time.time()
def fm(s):
    if not s.startswith('---\n'): return None,''
    h,_,b=s[4:].partition('\n---\n'); return h,b
def field(h,k):
    m=re.search(r'^%s: ?(.*)$'%k,h,re.M); return m.group(1).strip().strip("'\"") if m else ''
def lst(h,k):
    m=re.search(r'^%s:\n((?:- .*\n?)+)'%k,h+'\n',re.M)
    return [x[2:].strip().strip("'\"") for x in m.group(1).splitlines()] if m else []
# collection paths per (library,name)
paths={}
ADDED=dict(sqlite3.connect('file:'+os.path.expanduser('~/Zotero/zotero.sqlite')+'?immutable=1',uri=True).execute('select key,dateAdded from items'))
for p in glob.glob(L+'collections/*.md'):
    h,_=fm(open(p).read()); 
    if h is None: continue
    paths[(field(h,'library'),field(h,'title'))]=field(h,'path') or field(h,'title')
docs=[]
for p in glob.glob(L+'sources/*.md'):
    s=open(p,errors='ignore').read(); h,b=fm(s)
    if h is None or field(h,'source')!='zotero': continue
    cols=lst(h,'collections')
    if not cols: continue
    lib=field(h,'library')
    ab=b.split('## Abstract',1)[1] if '## Abstract' in b else ''
    text=' '.join([field(h,'title')]*2+lst(h,'authors')+[field(h,'publication'),field(h,'publisher'),ab[:3000]])
    k=field(h,'  key').split(':')[-1]
    docs.append(dict(added=ADDED.get(k,''),title=re.sub(r'[^a-z0-9]','',field(h,'title').lower()),lib=lib,cols={paths.get((lib,c),c) for c in cols},text=text,file='attachment:' in h,ab=bool(ab.strip())))
stop=set('the a an of and in to for on with by from at is are as its or be this that into'.split())
tok=lambda t:[w for w in re.findall(r'[a-z0-9]+',t.lower()) if len(w)>2 and w not in stop and not w.isdigit()]
df=collections.Counter()
tf=[]
for d in docs:
    c=collections.Counter(tok(d['text'])); tf.append(c); df.update(c.keys())
N=len(docs)
vec=[]
for c in tf:
    v={w:(1+math.log(n))*math.log(N/df[w]) for w,n in c.items() if df[w]>1}
    z=math.sqrt(sum(x*x for x in v.values())) or 1; vec.append({w:x/z for w,x in v.items()})
post=collections.defaultdict(list)
for i,v in enumerate(vec):
    for w,x in v.items(): post[w].append((i,x))
pop=collections.Counter(c for d in docs for c in d['cols'])
top=lambda c:c.split(' / ')[0]
K=15
OLDER=len(sys.argv)>1
res=[]
for i,v in enumerate(vec):
    sc=collections.defaultdict(float)
    for w,x in v.items():
        if len(post[w])>400: continue
        for j,y in post[w]:
            if j!=i and docs[j]['title']!=docs[i]['title'] and (not OLDER or (docs[j]['added'] and docs[j]['added']<docs[i]['added'])): sc[j]+=x*y
    nb=sorted(sc.items(),key=lambda kv:-kv[1])[:K]
    votes=collections.defaultdict(float)
    for j,s in nb:
        for c in docs[j]['cols']: votes[c]+=s
    ranked=sorted(votes.items(),key=lambda kv:-kv[1])
    best=ranked[0][1] if ranked else 0
    tot=sum(x for _,x in ranked) or 1
    res.append(dict(r=[c for c,_ in ranked],conf=best/tot if ranked else 0,sim=nb[0][1] if nb else 0,d=docs[i]))
def rate(rs,k,f=lambda c:c):
    return sum(1 for r in rs if {f(c) for c in r['r'][:k]} & {f(c) for c in r['d']['cols']})/max(len(rs),1)
print('works',N,'collections used',len(pop),'libraries',len({d['lib'] for d in docs}),'with abstract',sum(d['ab'] for d in docs),'with file',sum(d['file'] for d in docs))
print('collections per work: mean %.2f'%(sum(len(d['cols']) for d in docs)/N), 'one only',sum(len(d['cols'])==1 for d in docs))
print('baseline most popular top1 %.2f'%(sum(1 for d in docs if pop.most_common(1)[0][0] in d['cols'])/N))
print('baseline top3 popular %.2f'%(sum(1 for d in docs if {c for c,_ in pop.most_common(3)} & d['cols'])/N))
for name,rs in [('all',res),('with file',[r for r in res if r['d']['file']]),('no abstract',[r for r in res if not r['d']['ab']])]:
    print('%-12s n=%4d top1 %.2f top3 %.2f top5 %.2f | top-level top1 %.2f top3 %.2f'%(name,len(rs),rate(rs,1),rate(rs,3),rate(rs,5),rate(rs,1,top),rate(rs,3,top)))
print('library of top guess right: %.2f'%(sum(1 for r in res if r['r'] and any(r['r'][0]==c for c in r['d']['cols']) or False)/N))
# confidence: sort by sim, coverage vs precision
rs=sorted(res,key=lambda r:-r['sim'])
for frac in (0.25,0.5,0.75,1.0):
    part=rs[:int(len(rs)*frac)]
    print('most similar %3d%%: top1 %.2f top3 %.2f (sim>=%.2f)'%(frac*100,rate(part,1),rate(part,3),part[-1]['sim']))
# by collection size of truth
small=[r for r in res if max(pop[c] for c in r['d']['cols'])<5]
print('works whose collections all have <5 works: n=%d top3 %.2f'%(len(small),rate(small,3)))
# time-split: hard to know order; random 80/20 not needed
dated=[r for r in res if r['d']['added']]
dated.sort(key=lambda r:r['d']['added'])
last=dated[-max(1,len(dated)//5):]
print('newest fifth n=%d (from %s) top1 %.2f top3 %.2f'%(len(last),last[0]['d']['added'][:7] if last else '-',rate(last,1),rate(last,3)))
print('seconds %.0f'%(time.time()-t0))
first={}
for r in dated:
    for c in r['d']['cols']:
        first.setdefault(c,r['d']['added'])
new_only=[r for r in last if all(first[c]>=r['d']['added'] for c in r['d']['cols'])]
known=[r for r in last if r not in new_only]
print('newest fifth: into collections that did not exist before %d of %d; of the rest top1 %.2f top3 %.2f | top-level top1 %.2f top3 %.2f'%(len(new_only),len(last),rate(known,1),rate(known,3),rate(known,1,top),rate(known,3,top)))
yrs=collections.Counter(r['d']['added'][:4] for r in dated); print('added per year',sorted(yrs.items()))
