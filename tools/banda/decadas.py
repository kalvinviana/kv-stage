"""Uma música por década (anos 80 a 2026), só com os programas de fábrica do KV (bancos K).
A bateria é gravada e tocada por bateristas de verdade; o KV toca todo o resto, menos o baixo de soul_90 e avenida_80.
uso: node tools/qa/testar-fabrica.js pasta; KV_BANDA_EST=pasta KV_BANDA_REF=... python3 decadas.py avenida_80 ..."""
import sys
from musica import *
from cancoes import r,frases,fim
from types import SimpleNamespace
EST=os.environ.get('KV_BANDA_EST','est');K={}
for a in sorted(glob.glob(EST+'/K*.txt')):
    l=open(a).read().split('\n');K[l[0][2:]]=[x for x in l[1:] if x]
def prg(nome,rot,m,dur,b=None,pts=None,ps=(),cc=None,oit=0):
    """toca um programa de fábrica inteiro (todas as seções e camadas dele)"""
    AT=.5;L=list(K[nome])+['param Realism 1','param MasterGain 0.4'];ult={};N=[]
    for a,z,k,v in sorted(m.ev):
        k+=oit;a+=AT;z+=AT
        if k in ult and ult[k][1]>a-.004:ult[k][1]=max(ult[k][0]+.01,a-.004)
        x=[a,z,k,v];ult[k]=x;N.append(x)
    for a,z,k,v in N:L+=[f'on {a:.5f} {k} {v}',f'off {z:.5f} {k}']
    L+=[f'cc {t+AT:.5f} {c} {v}' for t,c,v in (m.cc if cc is None else cc)]+[f'p {t+AT:.5f} {k} {v}' for t,k,v in ps]
    open(TMP+rot+'.txt','w').write('\n'.join(L))
    subprocess.run([KV,'--eventos',TMP+rot+'.txt',TMP+rot+'.wav',str(dur+AT)],check=True,stdout=subprocess.DEVNULL)
    x=sf.read(TMP+rot+'.wav',dtype='float32')[0][int(AT*SR):]
    return (dinamica(x,b,pts) if pts else x).view(DoKV)
def so_caixa(b,ks=(37,38,40)):return SimpleNamespace(ev=[e for e in b.ev if e[1] in ks])
def gate(b,D,g,rt=1.6,corte=.24):
    """caixa dos anos 80: sala grande cortada de repente"""
    x=bateria(so_caixa(b),D,g,.3);h=sala_ir(g,rt,.004);k=int(corte*SR);h=h[:k+960].copy();h[k:]*=np.linspace(1,0,len(h)-k)[:,None]
    return np.stack([fftconvolve(np.asarray(x)[:,c],h[:,c])[:len(x)] for c in(0,1)],1).astype('f4')
def sustenta(m,pr,vz,v,de=0,ate=999,legato=.2):
    for (p,d,c),z in zip(pr,vz):
        if de*16<=p<ate*16:
            for k in z:m.nota(p,d+legato,k,v,extra=m.rng.uniform(0,.018))
def esquerda(m,pr,v,de=0,ate=999,lo=33,oitava=False):
    for p,d,c in pr:
        if de*16<=p<ate*16:
            k=grave(c,lo);m.nota(p,d-.5,k,v)
            if oitava:m.nota(p,d-.5,k-12 if k-12>=24 else k+12,v-8)
def pedais(m,pr):m.pedal([(p,p+d-.25) for p,d,_ in pr])
def voz(pr,lo,hi,c):return conduz([x for _,_,x in pr],lo,hi,c)

def avenida_80():
    g=r(80);b=Bat('drummer7/session2/27',2,25,entra=4,sai=24);D=fim(b,24,5.5)
    V='Ebadd9 | Gm7 | Abmaj9 | Bb9sus |';C='Ab | Bb | Gm7 | Cm9 | Ab | Bb | Ebadd9/G | Bb9sus |'
    pr=prog(V+'Ebadd9 | Gm7 | Abmaj9 | Bb9sus | Cm9 | Gm7 | Abmaj9 | Bb9sus |'+C+'Abmaj9 | Bb9sus | Abmaj9 | Bb9sus | Ebadd9');vz=voz(pr,53,72,62)
    m=Mao(b,g,.004)
    for (p,d,c),z in zip(pr,vz):
        z=sorted(z);z4=(z+[z[0]+12])[:4];f=8 if 192<=p<320 else 0;m.nota(p,d-.5,grave(c,36),66+f)
        if p==384:m.bloco(p,22,[51,58,62,67,70],60,.06);break
        m.bloco(p+.02,5.5,z4,62+f,.012);m.nota(p+6,2,z4[1],50+f);m.nota(p+7,3,z4[3],58+f);m.bloco(p+10,3.5,z4[1:],60+f,.008);m.nota(p+14,1.8,z4[2],50+f)
    frases(m,0,'r/16|r/16|r/8 C5/2 Eb5/2 G5/4|F5/10~ r/6',74);pedais(m,pr)
    x=prg('Balada FM e Cauda','a80k',m,D)
    pd=Mao(b,g,-.05);sustenta(pd,pr,voz(pr,55,76,65),70,4);y=prg('Cordas de Fita 84','a80p',pd,D,b,[(0,-9),(4,-6),(11,-2),(12,0),(20,-2),(24,-6)])
    br=Mao(b,g);acomp(br,pr,voz(pr,56,75,66),['0/2> 6/1.5 8/5','0/2> 3/1.5< 6/7'],92,.002,12,20);z=prg('Metais de Arena','a80m',br,D)
    l=Mao(b,g,.012);frases(l,64,'r/4 G4/2 Bb4/2 Eb5/6~ D5/2|D5/4 C5/2 Bb4/6 r/4|r/4 C5/2 Eb5/2 G5/6~ F5/2|F5/6 Eb5/2 C5/4 r/4|r/4 Eb5/2 G5/2 Bb5/6~ G5/2|F5/4 D5/2 Bb4/6 r/4|r/2 Ab4/2 C5/2 Eb5/2 G5/4 F5/2 Eb5/2|F5/8~ G5/4 Ab5/4',84)
    w=prg('Solo Voyager','a80l',l,D)
    s=Mao(b,g,.01);frases(s,192,'C6/6> Bb5/2 Ab5/4 Eb5/4|D5/4 F5/4 Bb5/8~|r/2 Bb5/2 D6/4> C6/2 Bb5/6|G5/10~ r/2 Eb5/2 F5/2|Ab5/6 G5/2 F5/4 Eb5/4|F5/4 Bb5/4 D6/8~|Eb6/8~> D6/2 Bb5/2 G5/4|F5/6 Eb5/2 C5/4 D5/4|C5/6 Eb5/2 G5/8~|F5/8~ r/8|r/4 C5/2 Eb5/2 Bb5/8~|Ab5/4 G5/4 F5/8~|G5/16~',92)
    u=prg('Solo de Teclado 82','a80s',s,D,b,[(12,0),(20,0),(24,-5)])
    bs=baixista(b,pr,g,86,4,24);bs.append((b.t(384),39,80,4))
    return mistura([(x,-20,0,0),(y,-24.5,0,0),(z,-25.5,0,0),(w,-21.5,0,.05),(u,-21.5,0,-.05),(bateria(b,D,g,.7),-20.5,.05,0),(gate(b,D,g),-25,0,0),(baixo(bs,D,g),-20.5,.02,0)],D,g,1.2)
def soul_90():
    g=r(90);b=Bat('drummer8/session1/4',4,25,sai=24);D=fim(b,24,4.5)
    A='Fm9 | Bb13 | Ebmaj9 | Cm9 |';pr=prog(A+A+'Abmaj9 | G7#9 | Cm9 | F13 | Abmaj9 | G7#9 | Cm9 | Cm9 |'+A+'Fm9 | Bb13 | Abmaj9 | G7#9 | Cm9');vz=voz(pr,50,68,59)
    m=Mao(b,g,.007);acomp(m,pr,vz,['0/3 6/1< 7/4>','2/1< 3/3> 10/1.5 14/2<','0/5 7/1< 10/4','0/2 3/1< 6/2> 11/3<'],72,.004,0,24);m.bloco(384,20,vz[-1],62,.03)
    x=prg('Rhodes Acid Jazz','s90k',m,D)
    st=Mao(b,g,-.05);sustenta(st,pr,voz(pr,58,79,68),64,8,16);sustenta(st,pr,voz(pr,58,79,68),64,20,25);y=prg('RnB Cristal','s90c',st,D,b,[(8,-3),(12,0),(16,-1),(24,-3)])
    o=Mao(b,g,.004)
    acomp(o,pr,voz(pr,60,79,69),['8/6','8/2 12/3>'],70,.002,16,24);z=prg('B3 Jazz','s90o',o,D,ps=[(b.t(20*16),'RotaryFast',1),(b.t(22*16),'RotaryFast',0)])
    l=Mao(b,g,-.06);  # o ataque da flauta demora
    frases(l,64,'r/2 C5/2 Eb5/2 G5/3 F5/1 r/2 Eb5/2 C5/2|D5/3 F5/1 G5/4~ r/4 D5/2 F5/2|G5/3 F5/1 D5/2 Bb4/4 r/2 Bb4/2 D5/2|Eb5/6~ D5/2 C5/4 r/4|r/2 C5/2 Eb5/2 G5/2 Bb5/4> Ab5/2 G5/2|B5/3 Ab5/1 F5/2 D5/4 r/2 B4/2 D5/2|Eb5/6 D5/2 G5/8~|r/4 A5/2 G5/2 Eb5/4 D5/4|C6/4> Bb5/2 G5/2 Eb5/4 r/4|r/2 B4/2 D5/2 F5/2 Ab5/3 G5/1 F5/2 D5/2|Eb5/10~ r/6',88)
    w=prg('Solo Flauta','s90f',l,D)
    s=Mao(b,g,.01);frases(s,240,'r/8 G4/2 Bb4/2 C5/4|r/1 C6/1 Bb5/1 Ab5/1 G5/2 F5/2 Eb5/2 C5/2 Eb5/2 F5/2|G5/3> F5/1 D5/2 Bb4/2 D5/4 r/4|r/2 Bb5/2 G5/1 F5/1 D5/2 F5/2 G5/2 Bb5/4|C6/3> Bb5/1 G5/2 Eb5/2 D5/4 C5/4|r/2 Ab5/2 G5/2 F5/2 Eb5/3 C5/1 Eb5/2 G5/2|F5/6~ D5/2 Bb4/4 r/4|C5/2 Eb5/2 G5/2 Bb5/2 C6/4> Bb5/2 G5/2|B5/4 Ab5/2 F5/2 D5/4 B4/4|C5/16~',92)
    u=prg('Solo Mini','s90s',s,D)
    bs=baixista(b,pr,g,90,0,24);bs.append((b.t(384),36,84,3.5))
    return mistura([(x,-20,0,-.05),(y,-26,0,0),(z,-26.5,0,.12),(w,-20.5,0,.05),(u,-21.5,0,0),(bateria(b,D,g,.35),-19.5,.03,0),(baixo(bs,D,g),-19.5,.01,0)],D,g,.6)
def janela_2000():
    g=r(20);b=Bat('drummer8/session2/39',4,29,entra=4,sai=28);D=fim(b,28,5)
    V='A | E/G# | F#m7 | Dadd9 |';C='Dadd9 | A/C# | E | F#m7 | Dadd9 | A/C# | E | E |'
    pr=prog(V*3+C+'Bm7 | Dadd9 | F#m7 | E | Dadd9 | E | F#m7 | Dadd9 | A');vz=voz(pr,52,68,59);m=Mao(b,g,.002)
    pad=['0/3> 4/2< 6/2 8/2> 10/2< 12/2 14/2<','0/3> 4/2< 6/4 10/2< 12/2> 14/2<'];acomp(m,pr,vz,pad,64,.003,0,12);acomp(m,pr,vz,pad,80,.003,12,20);acomp(m,pr,vz,['0/12'],62,.02,20,23);acomp(m,pr,vz,pad,82,.003,23,28);m.bloco(448,24,vz[-1],62,.05)
    esquerda(m,pr,68,0,12);esquerda(m,pr,82,12,29,33,True)
    mel='r/4 C#5/2 D5/2 E5/4 C#5/4|B4/6 r/2 G#4/2 B4/2 E5/4|C#5/6~ B4/2 A4/4 r/4|r/4 A4/2 D5/2 F#5/6~ E5/2|E5/4 C#5/2 E5/2 A5/6~ G#5/2|G#5/4 E5/4 B4/4 r/4|r/2 C#5/2 E5/2 A5/2 G#5/4 E5/4|F#5/8~ E5/4 F#5/4|'
    ref='A5/6> F#5/2 D5/4 F#5/4|E5/6 C#5/2 E5/8~|r/2 E5/2 G#5/2 B5/2 B5/4> A5/2 G#5/2|A5/10~ r/2 F#5/2 G#5/2|A5/6> B5/2 C#6/2 D6/6~|C#6/4 A5/4 E5/8~|B5/6> A5/2 G#5/4 E5/4|F#5/4 G#5/4 B5/8~|'
    fin='D5/8~ F#5/8~|A5/8~ F#5/8~|E5/8~ C#5/8~|B4/4 E5/4 G#5/4 B5/4|C#6/4> D6/4 A5/8~|B5/6 A5/2 G#5/4 B5/4|C#6/6> B5/2 A5/8~|F#5/4 E5/4 D5/4 B4/4|C#5/16~'
    frases(m,64,mel+ref+fin,88);pedais(m,pr);x=prg('Piano Pop 2005','j00k',m,D)
    st=Mao(b,g,-.12);sustenta(st,pr,voz(pr,55,76,64),72,8);y=prg('Trilha Hibrida','j00c',st,D,b,[(8,-8),(12,0),(20,-4),(24,1),(28,-4)])
    o=Mao(b,g);frases(o,192,ref+fin,80);z=prg('Solo Serra Portamento','j00s',o,D,b,[(12,0),(20,-6),(23,-3),(24,0),(28,-6)])
    bs=baixista(b,pr,g,88,4,28);bs.append((b.t(448),33,84,4))
    return mistura([(x,-19.5,0,0),(y,-24,0,0),(z,-26,0,.06),(bateria(b,D,g,.6),-20,.06,0),(baixo(bs,D,g),-20,.02,0)],D,g,1.)
def farol_2010():
    g=r(10);b=Bat('drummer8/session2/37',4,29,entra=4,sai=28);D=fim(b,28,5)
    A='Fmaj9 | G6 | Am9 | Em7 |';pr=prog(A*3+'Dm9 | Am9 | Fmaj9 | G6 | Dm9 | Am9 | Fmaj9 | Em7 |'+A+A+'Am9');vz=voz(pr,53,72,62)
    m=Mao(b,g);sustenta(m,pr,vz,76);x=prg('Synthwave 2014','f10k',m,D,b,[(0,-5),(4,-2),(12,-3),(20,0),(28,-2)],ps=[])
    c=Mao(b,g,.004);acomp(c,pr,voz(pr,57,76,66),['0/2 3/1< 6/2> 10/1.5< 12/2','2/1.5< 6/2> 8/1.5 11/1< 14/2'],80,.003,4,12);acomp(c,pr,voz(pr,57,76,66),['0/2 3/1< 6/2> 10/1.5< 12/2','2/1.5< 6/2> 8/1.5 11/1< 14/2'],86,.003,20,28);y=prg('Indie Coro 2012','f10c',c,D)
    l=Mao(b,g,.01);frases(l,64,'r/2 A4/2 C5/2 E5/4 D5/2 C5/4|B4/6~ D5/2 G5/8~|E5/8~ r/2 C5/2 D5/2 E5/2|G5/6 E5/2 B4/4 r/4|A5/6> G5/2 E5/4 C5/4|D5/4 B4/4 D5/2 E5/2 G5/4|A5/4 B5/2 C6/6~ B5/2 A5/2|B5/8~ G5/4 E5/4',88)
    frases(l,320,'C6/6> B5/2 A5/4 E5/4|D5/2 G5/2 B5/6~ A5/2 G5/4|E5/4 A5/2 C6/6~ D6/4|B5/6> G5/2 E5/8~|r/2 C5/2 E5/2 A5/2 C6/4 B5/2 A5/2|G5/8~ D5/4 E5/4|E5/3 G5/1 A5/4~ r/2 E5/2 D5/2 C5/2|B4/8~ D5/8~|E5/16~',94)
    z=prg('Solo Serra Portamento','f10s',l,D)
    h=Mao(b,g,.006);frases(h,192,'r/4 F5/2 A5/2 r/2 A5/1 G5/1 F5/2 E5/2|r/2 E5/2 G5/2 E5/2 C5/4 r/4|r/4 C5/2 E5/2 r/2 G5/1 E5/1 C5/2 A4/2|B4/4 D5/2 G5/6~ r/4|r/2 F5/2 A5/2 C6/2 A5/2 G5/2 F5/2 E5/2|E5/6 C5/2 r/2 C5/2 E5/2 G5/2|A5/4 G5/2 E5/2 C5/4 E5/4|D5/4 B4/4 G4/4 B4/4',90)
    w=prg('Vocal Picado 2015','f10v',h,D)
    bx=Mao(b,g);bx.ev=[(t,t+d,k+12,v) for t,k,v,d in baixista(b,pr,g,92,4,28)]+[(b.t(448),b.t(448)+3.5,45,86)];u=prg('Baixo Tres Motores','f10b',bx,D)
    return mistura([(x,-22,0,0),(y,-24.5,0,-.08),(z,-21,0,.03),(w,-21.5,0,0),(bateria(b,D,g,1.),-19.5,.12,0),(u,-20,0,0)],D,g,1.3)
def feltro_2026():
    g=r(26);b=Bat('drummer8/session1/23',4,21,entra=8,sai=16);D=fim(b,20,6.5)
    P='Dm9 | Bbmaj9 | Fmaj9/A | C69 |';pr=prog(P*2+'Gm9 | Dm9 | Bbmaj9 | Fmaj9 | Gm9 | Dm9 | Bbmaj9 | A7b13 |'+P+'Dm9');vz=voz(pr,50,66,58);m=Mao(b,g,.006)
    acomp(m,pr,vz,['0/7 8/3< 11/4<','0/5 6/2< 9/6<'],52,.018,0,8);acomp(m,pr,vz,['0/6 7/1< 10/5','0/3 4/2< 8/7'],60,.01,8,16);acomp(m,pr,vz,['0/14'],46,.04,16,20);m.bloco(320,28,vz[-1],44,.09)
    esquerda(m,pr,54,0,21,33)
    frases(m,0,'r/4 A5/4 F5/2 E5/6~|r/4 D5/2 F5/2 A5/8~|G5/6 E5/2 C5/8~|r/4 D5/2 E5/2 G5/8~|A5/6> F5/2 E5/4 D5/4|C5/4 D5/4 F5/8~|E5/6 G5/2 C6/8~|A5/4 G5/4 E5/8~',66)
    frases(m,256,'F5/8~ E5/8~|D5/6 F5/2 A5/8~|G5/8~ E5/8~|D5/4 E5/4 G5/8~|F5/16~',56);pedais(m,pr);x=prg('Piano Feltro e Ar','n26k',m,D)
    a=Mao(b,g,-.1);sustenta(a,pr,voz(pr,57,77,67),66,2);y=prg('Ambiente 2023','n26a',a,D,b,[(2,-10),(6,-2),(8,0),(16,0),(20,-3)])
    q=Mao(b,g,-.03);sustenta(q,pr,voz(pr,50,69,60),78,8,17);esquerda(q,pr,80,8,17,36);z=prg('Cinema 2026','n26c',q,D,b,[(8,-7),(12,-1),(15,1),(17,-6)])
    l=Mao(b,g,.012);frases(l,128,'Bb5/8~ A5/4 F5/4|E5/6 F5/2 A5/8~|D6/8~> C6/4 A5/4|C6/6 A5/2 G5/8~|Bb5/4 C6/2 D6/6~ Bb5/4|A5/8~ F5/4 E5/4|D5/4 F5/4 A5/4 D6/4|C#6/10~> A5/2 G5/4',88)
    w=prg('Solo de Dois Mundos','n26s',l,D,oit=-12)
    bx=Mao(b,g);bx.ev=[(t,t+d,k+12,v) for t,k,v,d in baixista(b,pr,g,88,8,16)]+[(b.t(256),b.t(256)+3,50,80)];u=prg('Baixo 808 e Fita','n26b',bx,D)
    d=bateria(b,D,g,.9);d=np.tanh(d/np.abs(d).max()*2.2).astype('f4');d=filtro(d,'low',13000,1)
    return mistura([(x,-20.5,0,0),(y,-25,0,0),(z,-23.5,0,0),(w,-22,0,0),(d,-22,.12,0),(u,-20.5,0,0)],D,g,1.6)
if __name__=='__main__':
    sai=os.environ.get('KV_BANDA_SAIDA','/tmp/novas');os.makedirs(sai,exist_ok=True)
    for a in sys.argv[1:]:
        x=globals()[a]();q=np.nonzero(np.abs(x).max(1)>.0008)[0][-1];x=x[:q+int(.3*SR)];x[-int(.8*SR):]*=np.linspace(1,0,int(.8*SR))[:,None]
        sf.write(f'{sai}/{a}.wav',x,SR,subtype='PCM_24');print(a,'%.1f s'%(len(x)/SR),flush=True)
