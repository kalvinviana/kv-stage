"""Toca um .sfz (o que basta para bateria e baixo): inclui, define, camadas de força, revezamento."""
import re,os,functools,numpy as np,soundfile as sf
from scipy.signal import resample_poly
SR=48000
class Sfz:
    def __init__(s,arq,cc=None,so=None):
        s.dir=os.path.dirname(arq);s.defs={};s.cc=cc or {};txt=s.le(arq)
        s.regs=[];h={'global':{},'master':{},'group':{}};nv=['global','master','group']
        for cab,corpo in re.findall(r'<(\w+)>([^<]*)',txt):
            ops=dict((k,v.strip()) for k,v in re.findall(r'(\w+)=(.*?)(?=\s+\w+=|\s*$|\n)',corpo,re.M))
            if cab in nv:
                i=nv.index(cab);h[cab]=ops
                for n in nv[i+1:]:h[n]={}
            elif cab=='region':
                r={**h['global'],**h['master'],**h['group'],**ops}
                if 'sample' in r and '*' not in r['sample'] and s.vale(r):s.regs.append(r)
            elif cab=='control':
                for k,v in ops.items():
                    if k.startswith('set_cc'):s.cc.setdefault(int(k[6:]),float(v))
        s.n={}
    def le(s,arq):
        t=open(arq,encoding='latin1').read();t=re.sub(r'//.*','',t);o=[]
        for l in t.replace('\r','').split('\n'):
            m=re.match(r'\s*#define\s+(\$\w+)\s+(\S+)',l)
            if m:s.defs[m[1]]=m[2];continue
            for k in sorted(s.defs,key=len,reverse=True):l=l.replace(k,s.defs[k])
            m=re.match(r'\s*#include\s+"(.*?)"',l)
            o.append(s.le(os.path.join(s.dir,m[1].replace('\\','/'))) if m else l)
        return '\n'.join(o)
    def vale(s,r):
        if r.get('trigger','attack')!='attack':return False
        if any(k.startswith(('on_locc','on_hicc','start_locc','sw_last')) for k in r):return False
        for k,v in r.items():
            m=re.match(r'(lo|hi)cc(\d+)$',k)
            if m:
                c=s.cc.get(int(m[2]),0)
                if (m[1]=='lo' and c<float(v)) or (m[1]=='hi' and c>float(v)):return False
        return True
    def acha(s,k,v,rng):
        g=lambda r,a,d:float(r.get(a,d));nota=lambda r,a,d:int(float(r.get(a,r.get('key',d))))
        c=[r for r in s.regs if nota(r,'lokey',0)<=k<=nota(r,'hikey',127) and g(r,'lovel',0)<=v<=g(r,'hivel',127)]
        s.n[k]=s.n.get(k,-1)+1;x=rng.random();o=[]
        for r in c:
            L=int(g(r,'seq_length',1));P=int(g(r,'seq_position',1))
            if s.n[k]%L!=P-1:continue
            if not g(r,'lorand',0)<=x<g(r,'hirand',1.0001):continue
            o.append(r)
        return o
    @functools.lru_cache(4096)
    def som(s,p):
        q=os.path.normpath(os.path.join(s.dir,s.defs.get('dp','')+p.replace('\\','/')))
        x,f=sf.read(q,dtype='float32',always_2d=True)
        if f!=SR:x=resample_poly(x,SR,f,axis=0).astype('f4')
        return np.repeat(x,2,1) if x.shape[1]==1 else x[:,:2]
    def toca(s,ev,dur,rng,oneshot=False,corta=(),rel=.12,vt=None):
        """ev: (t, nota, força, duração). corta: pares (nota que cala, notas caladas)."""
        out=np.zeros((int(dur*SR),2),'f4');viva={}
        for t,k,v,d in sorted(ev):
            i=max(0,int(t*SR))
            for a,bs in corta:
                if k==a:
                    for b in bs:
                        for (j,x) in viva.pop(b,[]):
                            n=max(0,i-j)
                            if n<len(x):
                                x[n:]*=np.exp(-np.arange(len(x)-n)/(.03*SR))[:,None]
            for r in s.acha(k,v,rng):
                x=s.som(r['sample'])
                g=10**(float(r.get('volume',0))/20)
                tr=float(r.get('amp_veltrack',100))/100 if vt is None else vt
                cur=[int(q[13:]) for q in r if q.startswith('amp_velcurve_')]
                top=max(cur) if cur and tr else 127
                g*=(1-tr)+tr*min(1,v/top)**2 if top>40 else (1-tr)+tr*(v/127)**1.2
                pk=float(r.get('pitch_keycenter',k)) if r.get('pitch_keycenter','').replace('.','').isdigit() else k
                st=(k-pk)*float(r.get('pitch_keytrack',100))/100+float(r.get('tune',0))/100
                n=len(x)
                if abs(st)>.02:
                    q=2**(st/12);ii=np.arange(0,n-1,q);j=ii.astype(int);fr=(ii-j)[:,None].astype('f4');x=x[j]*(1-fr)+x[j+1]*fr
                x=x*g
                if not oneshot:
                    m=int(d*SR)
                    if m<len(x):
                        x=x[:m+int(6*rel*SR)].copy();x[m:]*=np.exp(-np.arange(len(x)-m)/(rel*SR))[:,None]
                viva.setdefault(k,[]).append((i,x))
        # (soma no fim, para os cortes valerem)
            if len(viva.get(k,[]))>3:
                j,x=viva[k].pop(0);e=min(len(out),j+len(x));out[j:e]+=x[:e-j]
        for l in viva.values():
            for j,x in l:
                e=min(len(out),j+len(x));out[j:e]+=x[:max(0,e-j)]
        return out
