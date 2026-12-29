"""Toca uma frase em cada programa de fábrica e mede volume, pico, cauda e CPU.
uso: node tools/qa/testar-fabrica.js pasta/est; python3 tools/programas/medir.py pasta [números]; grava pasta/med.json e pasta/wav"""
import os,sys,re,json,subprocess,random,wave
from concurrent.futures import ThreadPoolExecutor
import numpy as np
D=os.path.dirname(os.path.abspath(__file__)); S=sys.argv[1]; K=D+'/../kv-nord/target/release/kv-demos'
SR=48000
nomes={};banco={};b=0;i=0;u={}
for ln in open(D+'/programas.txt'):
    ln=ln.strip()
    if ln.startswith('##'): b+=1
    elif ln and ln[0]!='#': i+=1; nomes[i]=ln.split(';')[0]; banco[i]=b; u[i]=ln
def N(s):
    m=re.match(r'([A-G])([#b]?)(-?\d)',s); return dict(C=0,D=2,E=4,F=5,G=7,A=9,B=11)[m[1]]+{'':0,'#':1,'b':-1}[m[2]]+12*(int(m[3])+1)
class F:
    def __init__(s,sd): s.e=[];s.r=random.Random(sd);s.T=6.0
    def n(s,t,d,k,v):
        t=max(0,t+s.r.uniform(-.008,.008)); v=max(1,min(127,int(v+s.r.uniform(-7,7))))
        s.e+=[(t,'on',k,v),(t+d,'off',k)]
    def ac(s,t,d,ks,v,esp=.012):
        for j,k in enumerate(ks.split()): s.n(t+j*esp,d-j*esp,N(k),v)
    def mel(s,t,q,txt,v):
        for x in txt.split():
            k,d=x.split(':');d=float(d)*q
            if k!='-': s.n(t,d*.96,N(k),v)
            t+=d
    def cc(s,n,a,b,t0,t1,p=24):
        for j in range(p+1): s.e.append((t0+(t1-t0)*j/p,'cc',n,int(a+(b-a)*j/p)))
def frase(i):
    f=F(i);b=banco[i];nm=nomes[i];x=u[i]
    if 'DIVIDIDO' in x:
        for t,k in [(0,'D2'),(.9,'A2'),(1.5,'C3'),(2.0,'G2'),(2.9,'D2'),(3.5,'F2'),(4.0,'C2'),(4.9,'G2')]: f.n(t,.5,N(k),95) if 'Clav' not in nm else f.ac(t,.18,k+' '+{'D2':'A2','A2':'E3','C3':'G3','G2':'D3','F2':'C3','C2':'G2'}[k],95)
        if 'Solo' in nm: f.mel(0,.5,'A4:1 C5:.5 D5:1.5 F5:1 E5:.5 D5:.5 C5:1 A4:2 G4:1 A4:2',96)
        else:
            for t,k in [(.5,'F4 A4 C5 E5'),(1.25,'F4 A4 C5 E5'),(2.5,'F4 B4 D5 A5'),(3.25,'F4 B4 D5 G5'),(4.0,'E4 G4 B4 D5')]: f.ac(t,.5 if t<4 else 1.6,k,84)
        return f
    bx=b==9 or (b>14 and nm.startswith('Baixo')) or nm in('Amapiano Log','Drum and Bass 2024','Rave Hoover','Electro Sujo 2006')
    if bx: # baixos
        ks='E2 E2 G2 A2 E2 D3 B2 A2 G2 E2'.split() if 'Taurus' not in nm else 'E2 - G2 - A2 - D2 - E2 -'.split()
        t=0
        for j,k in enumerate(ks):
            if k!='-': f.n(t,.42 if j%3 else .28,N(k),104 if j%4==0 else 88)
            t+=.5 if j%3!=1 else .375
        f.n(t,1.0,N('E2'),100)
        if 'roda' in x or 'Dubstep' in nm: f.cc(1,0,110,1.5,4.5)
        return f
    if b==10 or (b>14 and nm.startswith('Solo')) or nm=='Vocal Picado 2015':
        f.mel(0,.5,'E4:1 G4:.5 A4:.5 B4:1.5 D5:.5 E5:2 D5:.5 B4:.5 A4:1 G4:.5 A4:.5 E4:2',98)
        if 'Duo' in nm: f.mel(2.0,.5,'B4:2 G4:1 E4:2',90)
        if 'roda' in x: f.cc(1,0,115,2.0,3.2);f.cc(1,115,0,3.4,4.2)
        return f
    if b==12 or 'BPM' in x:
        f.ac(0,2.9,'A3 C4 E4 G4',92);f.ac(3.0,2.4,'F3 A3 C4 E4',92)
        if 'roda' in x: f.cc(1,0,110,1.0,4.5)
        return f
    pad=b==11 or any(w in nm for w in ['Coral','Coro','Nuvem','Gelo','Solina','Tubos','Vetor','Giro','Arco','Pad','Cordas','Quatro','Tudo','Ruido','Catedral','Vogais','Filtro no','Noite','Nuvem','Muro','Ambiente','Cinema','Trilha','Metais de','Super Serra 2','Synthwave','Queda','Future','Synthpop','Trance 98','Voz e'])
    if pad:
        f.ac(0,2.8,'D3 A3 C4 F4 A4' if 'Tubos' not in nm else 'D2 D3 A3 D4 F4 A4',82);f.ac(3.0,2.6,'Bb2 F3 A3 D4 F4' if 'Tubos' not in nm else 'Bb1 Bb2 F3 Bb3 D4 F4',86)
        if b==11: f.mel(1.0,.5,'A5:2 G5:1 F5:1 -:1 D5:3',72)
        if 'Vogais' in nm: f.e+=[(t,'p','VocVowel',v) for t,v in [(1,.1),(1.7,.5),(2.4,.9),(3.4,.2),(4.2,.7)]]
        if 'roda' in x: f.cc(1,0,110,1.5,4.0)
        return f
    if 'Eco' in nm or 'Dub' in nm or 'Reggae' in nm or 'Ska' in nm:
        for t in (.3,.9,1.5,2.1,2.7,3.3): f.ac(t,.16,'A3 C4 E4' if t<2 else 'G3 B3 D4',92)
        return f
    if b==3 and 'Clav' in nm:
        for t,k,d in [(0,'E3',.12),(.25,'E4 G4',.1),(.375,'E3',.1),(.625,'D4 A4',.1),(.875,'E3',.1),(1.0,'G3',.12),(1.25,'E4 G4',.1),(1.5,'A3',.2),(1.875,'B3',.1),(2.0,'E3',.12),(2.25,'E4 G4',.1),(2.375,'E3',.1),(2.625,'D4 A4',.1),(3.0,'G3 D4',.25),(3.375,'A3 E4',.2),(3.75,'E3 B3 E4',1.2)]: f.ac(t,d,k,100 if t%1==0 else 80)
        return f
    # teclas: acompanhamento com a esquerda e melodia, do fraco ao forte
    ps=b<=3 or b>=14
    pedal=ps and 'Clav' not in nm
    for j,(t,l,r) in enumerate([(0,'D2 A2','F3 A3 C4 E4'),(1.5,'G2','F3 A3 B3 E4'),(3.0,'C2 G2','E3 G3 B3 D4')]):
        if pedal: f.e+=[(t+.12,'cc',64,127),(t+1.45 if j<2 else 5.6,'cc',64,0)]
        f.ac(t,1.35,l,72+6*j);f.ac(t+.02,.6,r,70+7*j);f.ac(t+.78,.6 if j<2 else 2.0,r,64+9*j)
    f.mel(.75,.375,'A4:1 C5:1 E5:1 D5:1 B4:1 A4:1 G4:1 -:.5 B4:.5 D5:1 G5:3',84)
    if 'roda' in x: f.cc(1,0,110,2.0,4.0)
    if 'Gospel' in nm: f.e+=[(3.2,'p','RotaryFast',0)]
    return f
def carga(p):
    w=wave.open(p); a=np.frombuffer(w.readframes(w.getnframes()),np.uint8).reshape(-1,w.getnchannels(),w.getsampwidth())
    v=(a[...,0].astype(np.int32)|a[...,1].astype(np.int32)<<8|a[...,2].astype(np.int32)<<16); v=np.where(v>=1<<23,v-(1<<24),v)
    return v/(1<<23)
def lufs(p):
    o=subprocess.run(['ffmpeg','-hide_banner','-nostats','-i',p,'-af','ebur128=peak=sample','-f','null','-'],capture_output=True,text=True).stderr
    m=[float(x) for x in re.findall(r' M:\s*(-?[\d.]+)',o)]; return max(m),float(re.findall(r'I:\s*(-?[\d.]+)',o)[-1])
def faz(i):
    import time
    os.makedirs(S+'/wav',exist_ok=True)
    est=open(f'{S}/est/K{i:04d}.txt').read(); f=frase(i)
    ev=sorted(f.e,key=lambda x:(x[0],{'off':0,'on':2}.get(x[1],1)))
    t=est+'param OutputBoost 6\nparam Realism 1\n'+'\n'.join(' '.join([e[1],f'{e[0]:.4f}']+[str(z) for z in e[2:]]) for e in ev)+'\n'
    a=f'{S}/wav/{i:04d}.txt';w=f'{S}/wav/{i:04d}.wav';open(a,'w').write(t)
    t0=time.time();r=subprocess.run([K,'--eventos',a,w,'7.5'],capture_output=True,text=True,env={**os.environ,'KV_NUCLEOS':'1'});dt=time.time()-t0
    if r.returncode: return i,None,r.stderr[-200:]
    x=carga(w); M,I=lufs(w)
    return i,dict(M=M,I=I,pico=20*np.log10(abs(x).max()+1e-9),fim=20*np.log10(np.sqrt((x[-SR//2:]**2).mean())+1e-9),dc=float(abs(x.mean(0)).max()),nan=not np.isfinite(x).all(),cpu=dt/7.5*100),''
if __name__=='__main__':
    q=[int(a) for a in sys.argv[2:]] or list(nomes)
    with ThreadPoolExecutor(4) as ex: R=list(ex.map(faz,q))
    json.dump({nomes[i]:m for i,m,_ in R},open(S+'/med.json','w'))
    for i,m,e in R:
        print(f'K{banco[i]:<2} {i:3d} {nomes[i]:26s}',e if not m else f"M {m['M']:6.1f} I {m['I']:6.1f} pico {m['pico']:6.1f} fim {m['fim']:6.1f} dc {m['dc']:.4f} cpu {m['cpu']:.1f}%")
