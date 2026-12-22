"""Banda: toque de bateristas de verdade (Groove MIDI Dataset), bateria e baixo gravados, KV nos teclados."""
import csv,glob,os,subprocess,numpy as np,mido,soundfile as sf
from scipy.signal import butter,sosfilt,fftconvolve
from sfz import Sfz,SR
REF=os.environ.get('KV_BANDA_REF','ref').rstrip('/')+'/';KV=os.path.join(os.path.dirname(os.path.abspath(__file__)),'../kv-nord/target/release/kv-demos');TMP='/tmp/banda/';os.makedirs(TMP,exist_ok=True)
PC=dict(C=0,D=2,E=4,F=5,G=7,A=9,B=11)
def n(s):
    i=1;a=0
    while s[i] in '#b':a+=1 if s[i]=='#' else -1;i+=1
    return PC[s[0]]+a+12*(int(s[i:])+1)
Q={'':[0,4,7],'m':[0,3,7],'maj7':[4,7,11,2],'maj9':[4,7,11,2],'m7':[3,7,10,2],'m9':[3,7,10,2],'m11':[3,5,10,2],'7':[4,10,2,7],'9':[4,10,2,7],'13':[10,4,9,2],'7#9':[4,10,3,7],'7b9':[4,10,1,7],'7b13':[10,4,8,1],'9sus':[5,10,2,7],'6':[4,9,2,7],'69':[4,9,2,7],'m7b5':[3,6,10,5],'dim7':[0,3,6,9],'add9':[4,7,0,2],'m6':[3,9,2,7],'sus':[0,5,7]}
def acorde(c):
    b=None
    if '/' in c:c,b=c.split('/')
    k=2 if len(c)>1 and c[1] in '#b' else 1
    r=n(c[:k]+'0')%12
    return r,(n(b+'0')%12 if b else r),Q[c[k:]]
def conduz(cs,lo=52,hi=72,centro=61):
    """Posições dos acordes com o menor movimento entre um e outro."""
    o=[];p=None
    for c in cs:
        r,_,iv=acorde(c);best=None
        for rot in range(len(iv)):
            for base in range(lo-12,hi):
                if base%12!=(r+iv[rot])%12:continue
                v=[base]
                for q in iv[rot+1:]+iv[:rot]:
                    x=v[-1]+1
                    while x%12!=(r+q)%12:x+=1
                    v.append(x)
                if v[0]<lo or v[-1]>hi+3:continue
                aperto=sum(v[i+1]-v[i]==1 and i==len(v)-2 for i in range(len(v)-1))
                k=abs(np.mean(v)-centro)*.35+aperto*4+(0 if p is None else abs(v[-1]-p[-1])*1.0+sum(min(abs(a-b) for b in p) for a in v))
                if best is None or k<best[0]:best=(k,v)
        if best is None:p=conduz([c],lo-4,hi+5,centro)[0]
        else:p=best[1]
        o.append(p)
    return o
class Bat:
    """Toque de um baterista: notas, e onde cada semicolcheia caiu de verdade."""
    MAPA={36:36,38:38,40:40,37:37,48:48,50:48,45:41,47:41,43:43,58:43,46:46,26:46,42:42,22:42,44:44,49:49,55:49,57:57,52:57,51:51,59:51,53:53}
    def __init__(s,id,ini,comp,entra=0,swing=False,sai=None):
        s.swing=swing
        r=next(r for r in csv.DictReader(open(REF+'groove/groove/info.csv')) if r['id']==id)
        s.bpm=float(r['bpm']);s.q=60/s.bpm;m=mido.MidiFile(REF+'groove/groove/'+r['midi_filename']);t=0;ev=[]
        for x in m:
            t+=x.time
            if x.type=='note_on' and x.velocity>0:ev.append((t,s.MAPA.get(x.note),x.velocity))
        t0=ini*4*s.q;t1=t0+comp*4*s.q
        s.ev=[(a-t0,k,v) for a,k,v in ev if t0-.03<=a<t1-.03 and k]
        s.comp=comp;d={}
        for a,k,v in s.ev:
            i=round(a/(s.q/4));d.setdefault(i,[]).append(a-i*s.q/4)
        tudo=[x for v in d.values() for x in v];s.med=float(np.median(tudo))
        por={j:np.median([x for i,v in d.items() if i%16==j for x in v]+[s.med]) for j in range(16)}
        s.pos={i:(float(np.median(d[i])) if i in d else por[i%16]) for i in range(comp*16+1)}
        s.ev=[x for x in s.ev if entra*4*s.q-.05-(s.q*2 if entra else 0)<=x[0]<(sai or comp)*4*s.q-.05]
        s.bumbo={round(a/(s.q/4)) for a,k,v in s.ev if k==36}
    def t(s,p):
        """tempo (s) da semicolcheia p (pode ser fração), no lugar em que o baterista tocou"""
        if s.swing:
            c=int(p//4);f=p-4*c;f=f*1.29 if f<=2 else 2.58+(f-2)*.71
            o=lambda c:s.pos.get(4*c,s.med)*.6
            return max(0,(4*c+f)*s.q/4+o(c)*(1-f/4)+o(c+1)*f/4)
        i=int(np.floor(p));f=p-i;g=lambda i:i*s.q/4+s.pos.get(i,s.med)
        return max(0,g(i)*(1-f)+g(i+1)*f)
kits={}
def bateria(b,dur,rng,sala=.5):
    if not kits:
        kits['c']=Sfz(REF+'virtuosity_drums/Programs/01-basic-kit.sfz');kits['s']=Sfz(REF+'virtuosity_drums/Programs/07-room-mic.sfz')
    ev=[(t,k,v,1) for t,k,v in b.ev];corta=((42,(46,)),(44,(46,)))
    p=kits['c'].toca(ev,dur,rng,True,corta);r=kits['s'].toca(ev,dur,rng,True,corta)
    return segura_pico(p+r*sala*np.sqrt((p**2).mean()/((r**2).mean()+1e-12)),13)
bx={}
def baixo(ev,dur,rng,tipo='eletrico'):
    if tipo not in bx:bx[tipo]=Sfz(REF+('karoryfer.black-and-blue-basses/Programs/04-babyblue_warm.sfz' if tipo=='eletrico' else 'dsmolken.double-bass/d_smolken_rubner_bass_pizz.sfz'))
    ev=sorted(ev);ev=[(t,k,v,min(d,(ev[i+1][0]-t-.005) if i+1<len(ev) else d)) for i,(t,k,v,d) in enumerate(ev)]
    if tipo=='eletrico':ev=[(max(0,t-.02),k,v,d+.02) for t,k,v,d in ev]  # o ataque da gravação demora 20 ms
    return bx[tipo].toca(ev,dur,rng,rel=.05,vt=None if tipo=='eletrico' else .8)
class Mao:
    """O que uma pessoa faz ao teclado: notas com início, força e duração próprios."""
    def __init__(s,b,rng,atras=0.):s.b=b;s.rng=rng;s.ev=[];s.cc=[];s.atras=atras
    def nota(s,p,dur,k,v,solta=.0,extra=0.):
        t=s.b.t(p)+s.atras+s.rng.normal(0,.004)+extra;f=max(t+.04,s.b.t(p+dur)+s.atras-solta+s.rng.normal(0,.01))
        s.ev.append((max(0,t),f,int(k),int(np.clip(v+s.rng.normal(0,3.5),8,124))))
    def bloco(s,p,dur,ks,v,rola=.004,solta=.02):
        for i,k in enumerate(sorted(ks)):
            topo=i==len(ks)-1
            s.nota(p,dur,k,v+(7 if topo else -4*(i==1)-2),solta,extra=i*rola*s.rng.uniform(.5,1.4))
    def frase(s,p,txt,v=88):
        """'E5/2 G5/1.5>' : nota/semicolcheias; > forte, < fraca, ~ ligada, ^X apojatura de X, r pausa"""
        for w in txt.split():
            nm,d=w.rstrip('><~').split('/');d=float(d);g=None
            if nm=='r':p+=d;continue
            if '^' in nm:g,nm=nm.split('^')
            f=v+(11 if '>' in w else -13 if '<' in w else 0)
            if g:s.nota(p,.4,n(g),f-18,extra=-.055)
            s.nota(p,d,n(nm),f,solta=-.03 if '~' in w else .015);p+=d
        return p
    def pedal(s,ps):
        for a,z in ps:s.cc+=[(s.b.t(a)+.05,64,127),(s.b.t(z)-.01,64,0)]
# KV_BANDA_FX=1: a sala dos teclados é o REVERB do próprio KV, e a sala feita aqui fica só para a bateria e o baixo
FX=bool(int(os.environ.get('KV_BANDA_FX','0')));SALA=(1,.14)
class DoKV(np.ndarray):pass
def efeitos(par):
    if not FX:return par
    s=par['sec'];return {**{s+'ReverbOn':1,s+'ReverbType':SALA[0],s+'ReverbMix':SALA[1]},**par}
def kv(nome,par,ev,dur,cc=(),bends=(),ps=()):
    x=toca(nome,efeitos(par),ev,dur,cc,bends,ps);return x.view(DoKV) if FX else x
def toca(nome,par,ev,dur,cc=(),bends=(),ps=()):
    """toca no motor do KV; ev = (início, fim, nota, força)"""
    AT=.5;ev=[(a+AT,z+AT,k,v) for a,z,k,v in ev];cc=[(t+AT,c,v) for t,c,v in cc];bends=[(t+AT,x) for t,x in bends];ps=[(t+AT,k,v) for t,k,v in ps]
    L=['param %sOn %d'%(x,x==par['sec']) for x in('Piano','Synth','Organ')]+['param MasterGain 0.4','param PianoWarmth 0.15','param SynthWarmth 0.2','param OrganWarmth 0.3','param MasterWarmth 0']
    L+=[f'param {k} {v}' for k,v in par.items() if k not in('sec','sfz','ar')]
    ult={}
    for a,z,k,v in sorted(ev):
        if k in ult and ult[k][1]>a-.004:ult[k][1]=max(ult[k][0]+.01,a-.004)
        x=[a,z,k,v];ult[k]=x;L.append(x)
    L=[y for x in L for y in([x] if isinstance(x,str) else [f'on {x[0]:.5f} {x[2]} {x[3]}',f'off {x[1]:.5f} {x[2]}'])]
    L+=[f'cc {t:.5f} {c} {v}' for t,c,v in cc]+[f'bend {t:.5f} {x:.4f}' for t,x in bends]+[f'p {t:.5f} {k} {v}' for t,k,v in ps]
    open(TMP+nome+'.txt','w').write('\n'.join(L))
    c=[KV,'--eventos',TMP+nome+'.txt',TMP+nome+'.wav',str(dur+AT)]+(['--piano',par['sfz']] if 'sfz' in par else [])
    subprocess.run(c,check=True,stdout=subprocess.DEVNULL);x=sf.read(TMP+nome+'.wav',dtype='float32')[0][int((AT+(.012 if par is PI or par.get('PianoStrRes') else 0))*SR):]
    return x+par.get('ar',0)*filtro(x,'high',1800 if par.get('PianoModel') else 3000,1)
def filtro(x,tipo,f,o=2):return sosfilt(butter(o,f,tipo,fs=SR,output='sos'),x,axis=0).astype('f4')
def nivel(x):
    y=filtro(x,'high',90);e=np.sqrt((y[:len(y)//9600*9600].reshape(-1,9600,2)**2).mean((1,2)));e=e[e>e.max()*.1]
    return 20*np.log10(np.sqrt((e**2).mean())+1e-9)
def segura_pico(x,crista):
    """compressor de bateria: ganho que desce antes do golpe e volta em 60 ms"""
    from scipy.ndimage import maximum_filter1d,uniform_filter1d
    teto=10**((nivel(x)+crista)/20);p=np.abs(x).max(1);g=np.minimum(1,(teto/np.maximum(maximum_filter1d(p,193),1e-9))**.8)
    a=np.exp(-1/(.06*SR/48));h=g[:len(g)//48*48].reshape(-1,48).min(1);y=1.
    for i in range(len(h)):y=min(h[i],1-(1-y)*a);h[i]=y
    return x*uniform_filter1d(np.pad(np.repeat(h,48),(0,len(x)-len(h)*48),mode='edge'),97)[:,None].astype('f4')
def sala_ir(rng,rt=.9,pre=.012):
    m=int(rt*1.3*SR);t=np.arange(m)/SR;h=np.zeros((m+int(pre*SR),2),'f4')
    for c in range(2):
        r=rng.normal(size=m);ag=sosfilt(butter(1,3500,'low',fs=SR,output='sos'),r)
        h[int(pre*SR):,c]=(.6*r*np.exp(-6.9*t/(rt*.45))+ag*1.5*np.exp(-6.9*t/rt))*np.minimum(1,t/.004)
    h=sosfilt(butter(1,180,'high',fs=SR,output='sos'),h,axis=0);return (h/np.sqrt((h**2).sum(0))).astype('f4')
def mistura(pistas,dur,rng,rt=.8):
    """pistas = (som, nível dB, envio para a sala, pan). Uma sala só para a banda inteira."""
    N=int(dur*SR);m=np.zeros((N,2),'f4');s=np.zeros((N,2),'f4')
    for x,db,env,pan in pistas:
        if isinstance(x,DoKV):env=0;x=np.asarray(x)
        x=np.pad(x[:N],((0,max(0,N-len(x))),(0,0)));x=x*10**((db-nivel(x))/20)*np.array([min(1,1-pan),min(1,1+pan)],'f4')
        m+=x;s+=x*env
    h=sala_ir(rng,rt);m+=np.stack([fftconvolve(s[:,c],h[:,c])[:N] for c in(0,1)],1)
    m=filtro(m,'high',28)
    m*=10**((-20-nivel(m))/20)
    # picos: ganho que desce antes (sem ceifar)
    p=np.abs(m).max(1);from scipy.ndimage import maximum_filter1d,uniform_filter1d
    g=np.minimum(1,.89/np.maximum(maximum_filter1d(p,481),1e-6));g=uniform_filter1d(g,481);m*=np.minimum(1,g)[:,None]
    f=int(2.2*SR);m[-f:]*=(np.linspace(1,0,f)**1.6)[:,None]
    print('   menor ganho da proteção %.1f dB, pico %.2f'%(20*np.log10(g.min()),np.abs(m).max()));return m
def performance(arq,t0,t1,trans=0):
    """trecho de uma apresentação gravada em MIDI (MAESTRO): notas e pedal como o pianista tocou"""
    m=mido.MidiFile(REF+'maestro/maestro-v3.0.0/'+arq);t=0;on={};ev=[];cc=[]
    for x in m:
        t+=x.time
        if x.type=='note_on' and x.velocity>0:on[x.note]=(t,x.velocity)
        elif x.type in('note_off','note_on') and x.note in on:
            a,v=on.pop(x.note)
            if t0<=a<t1:ev.append((a-t0,t-t0,x.note+trans,v))
        elif x.type=='control_change' and x.control==64 and t0-2<=t<t1+3:cc.append((max(0,t-t0),64,x.value))
    return ev,cc

class Livre:
    """sem bateria: andamento que respira no fim de cada frase"""
    def __init__(s,bpm,comp,rng,frase=4):
        q=60/bpm;s.q=q;T=[0.]
        for i in range(comp*16+64):
            x=(i/16%frase)/frase;T.append(T[-1]+q/4*(1+.05*np.cos(2*np.pi*x)+.16*max(0,x-.86)/.14)*(1+rng.normal(0,.008)))
        s.T=np.array(T);s.bumbo=set();s.ev=[]
    def t(s,p):return float(np.interp(p,np.arange(len(s.T)),s.T))
def prog(txt):
    """'Am9 | Dm9 G13' -> [(posição, duração, acorde)]"""
    o=[]
    for c,b in enumerate(txt.split('|')):
        a=b.split();o+=[(c*16+i*16//len(a),16//len(a),x) for i,x in enumerate(a)]
    return o
def acomp(m,pr,vz,pad,v,rola=.004,de=0,ate=999):
    """padrão '0/3> 6/2<' em cada compasso; acorde do momento (antecipa quando a nota atravessa a troca)"""
    for c in range(de,min(ate,max(p for p,_,_ in pr)//16+1)):
        ps=pad[c%len(pad)] if isinstance(pad,list) else pad
        for w in ps.split():
            a,d=w.rstrip('<>').split('/');a=float(a);d=float(d);p=c*16+a
            j=max(i for i,(q,_,_) in enumerate(pr) if q<=p+(1.01 if d>=2 and a%4==3 or a%16>=14 and d>=2 else 0))
            m.bloco(p,d,vz[j],v+(9 if '>' in w else -13 if '<' in w else 0)+m.rng.normal(0,3),rola)
def grave(c,lo=28):
    _,b,_=acorde(c);k=lo
    while k%12!=b:k+=1
    return k
def baixista(b,pr,rng,v=88,de=0,ate=999,lo=28):
    """fundamental junto com o bumbo do baterista, quintas, notas mortas e aproximação para o acorde seguinte"""
    ev=[]
    for j,(p,d,c) in enumerate(pr):
        if not de*16<=p<ate*16:continue
        r=grave(c,lo);prox=grave(pr[j+1][2],lo) if j+1<len(pr) else r
        g=sorted({p}|{x for x in b.bumbo if p<x<p+d-1});g=[x for i,x in enumerate(g) if i==0 or x-g[i-1]>1]
        if d>=16 and len(g)<3:g+=[p+10] if p+10 not in g else []
        g=sorted(g);ap=prox!=r and rng.random()<.75 and p+d-2>g[-1]
        for i,x in enumerate(g):
            q5=6 if any(z in c.split('/')[0] for z in('dim','m7b5')) else 7
            k=r if i==0 or rng.random()<.6 else (r+q5 if r+q5<46 else r+q5-12 if r+q5-12>=28 else r)
            fim=g[i+1] if i+1<len(g) else p+d-(2 if ap else 0)
            t=b.t(x)+rng.normal(.004,.004);ev.append((t,k,int(np.clip(v+(6 if i==0 else -4)+rng.normal(0,4),40,120)),max(.09,(b.t(fim)-t)*(.93 if fim-x>3 else .7))))
        if ap:
            k=prox+(1 if rng.random()<.35 and r>prox else -1 if prox>28 else 2);t=b.t(p+d-2)+rng.normal(.004,.004);ev.append((t,k,int(v-8),(b.t(p+d)-t)*.8))
    return ev
def andante(b,pr,rng,v=82):
    """baixo caminhando em semínimas"""
    ev=[];ant=None
    for j,(p,d,c) in enumerate(pr):
        _,_,iv=acorde(c);r=grave(c,31);nx=grave(pr[(j+1)%len(pr)][2],31);tons=sorted({k for k in range(29,53) if (k-r)%12 in {x%12 for x in iv if x%12 in(3,4,6,7,8,10,11)}|{0}})
        if ant and abs(r+12-ant)<abs(r-ant) and r+12<50:r+=12
        n_=d//4;ks=[r]
        for i in range(1,n_-1):
            perto=[k for k in tons if 0<abs(k-ks[-1])<=5 and k not in ks[-2:]] or tons;alvo=ks[-1]+(nx-ks[-1])*i/(n_-1)+rng.normal(0,2.5);ks.append(min(perto,key=lambda k:abs(k-alvo)))
        if n_>1:ks.append(nx+(1 if ks[-1]>nx else -1))
        ant=ks[-1]
        for i,k in enumerate(ks):
            t=b.t(p+4*i)-.006+rng.normal(0,.005);ev.append((t,k,int(v+(5 if i%2 else 0)+rng.normal(0,4)),(b.t(p+4*i+4)-t)*.95))
            if rng.random()<.12:ev.append((b.t(p+4*i+2),k,int(v-28),.1))
    return ev
def esc(b,txt,v=90,p=0,rng=None):
    """linha de baixo escrita"""
    ev=[]
    for w in txt.replace('|',' ').split():
        nm,d=w.rstrip('<>').split('/');d=float(d)
        if nm!='r':t=b.t(p)+rng.normal(.002,.004);ev.append((t,n(nm),int(v+(10 if '>' in w else -16 if '<' in w else 0)+rng.normal(0,4)),(b.t(p+d)-t)*.85))
        p+=d
    return ev
def dinamica(x,b,pts):
    """curva de volume tocada (pedal de expressão): [(compasso, dB)]"""
    t=np.arange(len(x))/SR;return x*(10**(np.interp(t,[b.t(c*16) for c,_ in pts],[d for _,d in pts])/20))[:,None].astype('f4')
RH=dict(ar=1.2,sec='Piano',PianoModel=1,sfz='EP1|'+REF+'jlearman.jRhodes3d/jRhodes3d-mono.sfz')
WU=dict(ar=.6,sec='Piano',PianoModel=3,sfz='EP3|'+REF+'GregSullivan.E-Pianos/Wurlitzer EP200/Wurlitzer EP200.sfz')
CP=dict(sec='Piano',PianoModel=6,sfz='EP6|'+REF+'GregSullivan.E-Pianos/CP80/CP80.sfz')
PI=dict(ar=.7,PianoTimbre=2,sec='Piano',PianoModel=0,PianoResonance=.6,PianoStrRes=1,sfz=os.environ.get('KV_BANDA_PIANO',REF+'piano.sfz'))
def AM(a,**k):return dict(sec='Synth',Attack=.03,Release=.35,sfz='SL1|'+REF+'vsco/'+a+'.sfz',**k)

# KV_BANDA_NORD=<pasta NORD do dono da biblioteca>: os teclados tocam as gravações da Nord dele, como no KV instalado.
# Os arquivos da Nord nunca entram no repositório.
NORD=os.environ.get('KV_BANDA_NORD','').rstrip('/')
if NORD:
    NORD+='/';EP='Electric Piano/'
    RH=dict(sec='Piano',PianoModel=1,PianoTimbre=2,sfz='EP1|'+NORD+EP+'EP2 Ideal Timbre Lrg 6.1.npno')
    RH2=dict(sec='Piano',PianoModel=2,sfz='EP2|'+NORD+EP+'EP8 Nefertiti XL 6.2.npno')
    WU=dict(sec='Piano',PianoModel=3,sfz='EP3|'+NORD+EP+'Wurlitzer 2  6.1.npno')
    CP=dict(sec='Piano',PianoModel=6,sfz='EP6|'+NORD+'Electric Grand CP/EGrand 3 Sml 6.1.npno')
    CLAV=dict(sec='Piano',PianoModel=4,sfz='EP4|'+NORD+'Clavinet/Clavinet D6  6.1.npno')
    PI=dict(sec='Piano',PianoModel=0,PianoResonance=.5,PianoStrRes=1,sfz=NORD+'Grand Piano/White Grand XL 6.3.npno')
    def SN(a,**k):return dict(sec='Synth',Attack=.005,Release=.3,sfz='SL1|'+NORD+a+'.nsmp4',**k)
    CORDAS='Strings/Strings Ensemble/SymphStr Legato Cls_ProjectSAM 4.1'
    def AM(a,**k):return {**SN({'OrganLoud':'Organ/Cathedral Organ All Stops_SR 4.1','OrganLoudPedal':'Organ/Cathedral Organ All Stops_SR 4.1','FHornSus':'Brass/Brass Ensemble/French Horns_KH 4.1'}.get(a,CORDAS)),'Attack':.02,**k}
else:
    RH2={**RH,'PianoModel':2,'sfz':RH['sfz'].replace('EP1','EP2')}
