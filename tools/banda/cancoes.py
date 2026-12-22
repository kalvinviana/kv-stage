import sys
from musica import *
def r(x):return np.random.default_rng(x)
def frases(m,p,txt,v):
    for l in txt.strip().split('|'):
        q=m.frase(p,l,v);assert abs(q-p-16)<1e-6,(q-p,l);p+=16
def fim(b,comp,cauda=3.):return b.t(comp*16)+cauda
def soul():
    g=r(1);b=Bat('drummer1/eval_session/4',0,17,entra=4,sai=16);D=fim(b,16,5)
    pr=prog('Abmaj9 | G7#9 | Cm9 | Bbm9 Eb13 | Abmaj9 | G7#9 | Cm9 | Bbm9 Eb13 | Abmaj9 | Gm7 | Fm9 | Bb9sus | Abmaj9 | G7b13 | Cm9 | Fm9 Bb13 | Ebmaj9')
    vz=conduz([c for _,_,c in pr],50,67,58);m=Mao(b,g,.008)
    acomp(m,pr,vz,['0/5 7/2< 10/5','0/6 10/2< 13/3','0/3 6/2< 8/6','0/7 8/6<'],62,.007,0,16);m.bloco(256,24,vz[-1],58,.03)
    frases(m,0,'r/16|r/10 F5/1 G5/1 B5/4|r/6 G5/2< Eb5/2 D5/2 C5/4|r/12 Eb5/2 F5/2|r/4 Eb5/2 F5/2 G5/3 Eb5/1 C5/4|B4/3 D5/1 F5/4 r/2 Eb5/2 D5/2 B4/2|C5/6 r/4 G5/1 Bb5/1 C6/4>|Bb5/3 Ab5/1 F5/4 r/2 Db5/2 Eb5/4|G5/3 F5/1 Eb5/4 r/4 C5/2 Eb5/2|D5/6 F5/2 Bb5/6 r/2|Ab5/3 G5/1 F5/2 Eb5/2 C5/4 r/4|r/2 Eb5/2 F5/2 Ab5/2 C6/6> Bb5/2|G5/8~ r/4 Eb5/2 G5/2|F5/3 Eb5/1 D5/4 B4/4 r/4|Eb5/2 D5/1 C5/9 r/4|r/2 G4/2 Bb4/2 C5/2 D5/3 F5/1 D5/4|Bb5/16',80)
    m.pedal([(p,p+d-.3) for p,d,_ in pr])
    lh=[(b.t(p)+.01,k,v,b.t(p+d)-b.t(p)) for p,d,c in pr[:5] for k,v in[(grave(c,36),60)]]
    m.ev+=[(t,t+d,k,v) for t,k,v,d in lh]
    x=kv('soul',{**RH,'PianoMod1On':1,'PianoMod1Type':1,'PianoMod1Rate':4.2,'PianoMod1Amount':.3},m.ev,D,m.cc)
    bs=baixista(b,pr,g,84,4,16);t=b.t(256);bs.append((t,27+12,80,3.))
    return mistura([(x,-20,.12,0),(bateria(b,D,g),-19.5,.05,0),(baixo(bs,D,g),-20,.02,0)],D,g,.8)
def samba():
    g=r(2);b=Bat('drummer5/session1/3',4,17,sai=16);D=fim(b,16,3.5)
    A='Dm9 G13 | Cmaj9 A7b13 | Dm9 G13 | Cmaj9 C#dim7';B='Fmaj9 Fm6 | Em7 A7b9 | Dm9 G7b9 | C69 A7b13'
    pr=prog('Dm9 G13 | Cmaj9 A7b13 |'+A+'|'+B+'|'+A+'| Dm9 G7b9 | C69 A7b13 | C69');vz=conduz([c for _,_,c in pr],50,67,58);m=Mao(b,g)
    acomp(m,pr,vz,['0/2 3/2 6/3> 10/1 13/3>','1/1< 4/2 7/3> 10/2 13/3'],64,.003,0,16);m.bloco(256,10,vz[-1],60,.02)
    a='r/3 E5/1 G5/2 F5/1 E5/3 D5/2 B4/1 A4/3|B4/3 G4/1 E5/4~ r/3 C#5/1 F5/2 E5/2|D5/3 E5/1 F5/2 A5/1 C6/3> B5/2 A5/1 F5/3|G5/6 r/2 E5/2 G5/2 Bb5/2 G5/2|'
    c='A5/3> G5/1 E5/4 Ab5/3 G5/1 D5/4|G5/3 F#5/1 D5/4 r/1 E5/1 G5/2 Bb5/4>|A5/3 F5/1 E5/4 r/1 D5/1 F5/2 Ab5/4|G5/3 E5/1 D5/2 C5/2 A4/5 r/3|'
    a2='r/3 E5/1 A5/2 G5/1 F5/3 E5/2 D5/1 B4/3|E5/3 D5/1 G5/4~ r/2 A5/1< Bb5/1 A5/1 G5/1 F5/1 E5/1|F5/3 A5/1 C6/2 E6/1> D6/3 B5/2 G5/1 E5/3|D5/2 E5/4 r/4 G5/2 E5/2 Bb4/2|'
    frases(m,32,a+c+a2+'A5/3 F5/1 E5/2 D5/1 F5/3 Ab5/2 F5/1 D5/3|E5/6 r/4 A5/2 G5/2 E5/2|D5/16~',84)
    x=kv('samba',{**RH2,'PianoMod1On':1,'PianoMod1Type':6,'PianoMod1Rate':4.8,'PianoMod1Amount':.35},m.ev,D)
    ev=[]
    for p,d,c in pr[:-1]:
        k=grave(c,28);q=k+7 if k+7<43 else k-5
        if 'dim' in c or 'b5' in c:q=k+6
        nx=grave(next((z for a_,_,z in pr if a_>=p+d),c),28)
        for a_,du,kk,v in[(0,2.6,k,84),(3,.8,k,64),(4,2.6,q,90),(7,.9,nx if p+8<256 else k,66)]:
            t=b.t(p+a_)+g.normal(0,.005);ev.append((t,kk,int(v+g.normal(0,4)),b.t(p+a_+du)-t))
    ev.append((b.t(256),36,84,2.5))
    return mistura([(x,-20,.1,.05),(bateria(b,D,g,.6),-23,.05,0),(baixo(ev,D,g,'acustico'),-21,.05,0)],D,g,.7)
def funk():
    g=r(3);b=Bat('drummer1/session1/4',4,19,sai=18);D=fim(b,18,3)
    pr=prog('Am9|D13|Am9|D13|Am9|D13|Am9|D13|Fmaj9|Em7|Dm9|E7#9|Am9|D13|Am9|D13|Am9|D13|Am9');vz=conduz([c for _,_,c in pr],50,68,59);m=Mao(b,g,.002)
    acomp(m,pr,vz,['0/1> 3/1 6/1< 10/1 11/1< 14/2>','2/1 3/1< 6/2> 9/1< 12/1 15/1<'],82,.001,0,8);acomp(m,pr,vz,['0/6 8/1< 11/4','0/5 7/2 10/1< 12/3'],76,.004,8,12);acomp(m,pr,vz,['0/1> 3/1 6/1< 10/1 11/1< 14/2>','2/1 3/1< 6/2> 9/1< 12/1 15/1<'],86,.001,12,18);m.bloco(288,3,vz[-1],104)
    s1='r/2 A5/1 C6/1 D6/2 C6/1 A5/1 G5/2 E5/1 G5/1 A5/3 r/1|r/4 D5/1 F5/1 F#5/2 A5/2 C6/1 A5/1 F#5/2 D5/2|';s2='E6/3> D6/1 C6/2 A5/2 r/2 G5/1 A5/1 C6/1 A5/1 G5/2|F5^F#5/1 G5/1 F#5/1 D5/1 C5/2 r/2 A4/1 C5/1 D5/2 F5/1 F#5/2 r/1|'
    frases(m,64,s1+s2+'A5/6 G5/2 E5/4 r/4|G5/6 F#5/2 D5/4 r/4|F5/3 E5/1 D5/2 F5/2 A5/6 r/2|G#5/2 B5/2 D6/2 G6/2> E6/4 r/4|'+'A5/1> C6/1 r/2 A5/1 C6/1 D6/2 Eb6/1 D6/1 C6/1 A5/1 G5/2 A5/2|C6/2 B5/1 A5/1 F#5/2 r/4 D5/1 E5/1 F#5/1 A5/1 C6/2|'+s2+'C6/1 r/1 A5/1 r/1 G5/1 A5/1 r/2 E5/1 G5/1 A5/2 C6/2 D6/2|D6/1 C6/1 A5/1 G5/1 F#5/2 D5/2 r/2 E5/1 G5/1 G#5/4>',92)
    x=kv('funk',{**WU,'PianoMod1On':1,'PianoMod1Type':0,'PianoMod1Rate':5.6,'PianoMod1Amount':.25,'PianoCompOn':1,'PianoCompAmount':.3},m.ev,D)
    a='A1/2> r/1 A1/1 r/2 G1/1 A1/1 C2/2 r/1 D2/1 D#2/1< E2/2 r/1';d='D2/2> r/1 D2/1< r/2 C2/1 D2/1 F2/1 F#2/2 r/1 A1/1 C2/1< G1/2';v=(a+'|'+d+'|')
    bs=esc(b,v*4+'F1/3> r/3 F1/2 C2/3 r/1 F1/2 F#1/2|G1/3> r/3 G1/2 D2/3 r/1 E1/2 E1/2|D2/3> r/3 D2/2 A1/3 r/1 D2/2 D#2/2|E1/3> r/1 E1/2 r/2 E1/2 G1/2 G#1/4'.replace('G1/3> r/3 G1/2 D2/3','E1/3> r/3 E1/2 B1/3')+'|'+v*3+'A1/6>',92,0,g)
    return mistura([(x,-20,.06,-.04),(bateria(b,D,g,.4),-19,.03,0),(baixo(bs,D,g),-19,.01,0)],D,g,.5)
def gospel():
    g=r(4);b=Bat('drummer1/session2/142',2,25,sai=24);D=fim(b,24,3.5)
    P='C6 | C7/E | F6 | F#dim7 | C6/G | A7b9 | D9 G13 | C6 |';pr=prog(P*2+P.replace('D9 G13 | C6 |','D9 G13 | F6 G13 |')+'C6')
    vz=conduz([c for _,_,c in pr],55,72,63);m=Mao(b,g);acomp(m,pr,vz,['2/1.6> 6/1.6 10/1.6> 14/1.6','2/1.6> 6/1 7/1< 10/1.6> 14/1.6'],80,.003,0,24)
    frases(m,0,'r/8 G5/2 A5/2 C6/4|r/16|r/8 C6/2 A5/2 F5/4|r/16|r/8 E5^E5/2 G5/2 C6/4|r/16|r/16|r/4 G5/2 A5/2 C6/2 D6/2 E6/4'.replace('E5^E5','D5^E5'),84)
    for p,d,c in pr:
        k=grave(c,36);m.nota(p,min(d,6),k,78);m.nota(p,min(d,6),k+12,70)
        if d>8:m.nota(p+8,5,k+7 if 'dim' not in c else k+6,70)
    m.bloco(384,14,[48,55,60,64,67,72],92,.02);x=kv('gosp',PI,m.ev,D)
    o=Mao(b,g,.004);v2=conduz([c for _,_,c in pr],50,64,57)
    for (p,d,c),z in zip(pr,v2):
        if p>=128:o.bloco(p,d-.4,z,80,.004)
    o.bloco(384,20,[48,55,60,64],80)
    frases(o,128,'G4/4 C5/4 E5/6 D5/2|C5/4 E5/4 G5/8~|A5/6 G5/2 F5/4 A5/4|C6/8 A5/4 Eb5/4|G5/6 E5/2 C5/6 r/2|E5/4 G5/4 Bb5/4 A5/4|F#5/4 A5/4 G5/2 F5/2 D5/4|C5/10 r/2 G5/2 A5/2|C6/6 A5/2 G5/4 E5/4|G5/2 A5/2 Bb5/4 G5/4 E5/4|F5/2 A5/2 C6/8~ D6/4|D6^Eb6/6 C6/2 A5/4 F#5/4|G5/2 C6/2 E6/8~ D6/2 C6/2|C#6/4 Bb5/4 G5/4 E5/4|F#5/2 A5/2 C6/4 B5/2 A5/2 F5/4|A5/4 C6/4 B5/4 D6/4|C6/16',90)
    ps=[(b.t(c*16),'RotaryFast',v) for c,v in[(11,1),(12,0),(16,1),(17.5,0),(20,1)]]
    y=kv('gorg',dict(sec='Organ',OrganModel=0,Drawbar1=8,Drawbar2=8,Drawbar3=8,Drawbar4=3,PercOn=1,PercThird=1,PercFast=1,VibOn=1,VibType=5,RotaryOn=1,RotaryFast=0,RotaryDrive=.12),o.ev,D,ps=ps)
    ev=[]
    for p,d,c in pr[:-1]:
        k=grave(c,28);q=k+7 if k+7<43 else k-5
        if 'dim' in c:q=k+6
        for i in range(d//4):t=b.t(p+4*i)+g.normal(0,.004);ev.append((t,[k,q][i%2] if d<16 or i<3 else grave(next(z for a,_,z in pr if a>=p+16),28)+(1 if g.random()<.4 else -1),int(90-6*(i%2)+g.normal(0,4)),(b.t(p+4*i+4)-t)*.85))
    ev.append((b.t(384),36,92,3))
    ev=[(t,max(28,k),v,d) for t,k,v,d in ev]
    return mistura([(x,-21,.1,-.12),(y,-20.5,.12,.08),(bateria(b,D,g),-20.5,.05,0),(baixo(ev,D,g),-20.5,.02,0)],D,g,.9)
def jazz():
    g=r(5);b=Bat('drummer10/session1/1',2,25,swing=True,sai=24);D=fim(b,24,4)
    P='Cm9|F13|Bbmaj9|Ebmaj9|Am7b5|D7b13|Gm9|G7b9|';pr=prog(P*3+'Gm9');pr[23]=(368,16,'D7b9');vz=conduz([c for _,_,c in pr],48,63,55);m=Mao(b,g,.006)
    acomp(m,pr,vz,['0/2 6/5<','6/2< 14/2','4/3 10/1.5<','2/6<','6/6 14/2<'],62,.004,0,24);m.bloco(384,20,vz[-1],56,.04)
    frases(m,0,'G5/6 Eb5/2 r/2 D5/2 C5/4|r/2 A4/2 C5/2 Eb5/2 D5/6 r/2|F5/6 D5/2 r/2 C5/2 Bb4/4|r/2 G4/2 Bb4/2 D5/2 C5/6 r/2|Eb5/6 C5/2 r/2 Bb4/2 A4/4|r/2 F#4/2 A4/2 C5/2 Bb4/4 A4/4|G4/2 Bb4/2 D5/2 F5/2 A5/6 G5/2|F5/4 Ab5/2 G5/2 r/2 F5/2 D5/2 B4/2|r/2 G5/2 Eb5/2 C5/2 D5/2 Eb5/2 G5/2 Bb5/2>|A5/4 r/2 C6/2 B5/2 Bb5/2 A5/2 F5/2|D5/2 F5/2 A5/2 C6/4> A5/2 F5/4|G5/2 F5/2 D5/2 Bb4/2 r/8|r/4 A4/2 C5/2 Eb5/2 G5/2> F5/2 Eb5/2|D5/2 F#5/2 A5/2 C6/2 Bb5/2 A5/2 F#5/2 Eb5/2|D5/6 Bb4/2 A4/4 r/4|r/4 B4/2 D5/2 F5/2 Ab5/2> G5/2 F5/2|Eb5/6 G5/2 Bb5/6 D6/2>|C6/2 A5/2 F5/2 G5/2 Ab5/2 A5/2 C6/4|D6/4 r/2 C6/2 A5/2 F5/2 D5/2 F5/2|F#5^G5/8 r/4 Bb5/2 D6/2|C6/2 A5/2 G5/2 Eb5/2 C5/4 r/4|r/2 F#5/2 A5/2 C6/2 Eb6/4> D6/2 C6/2|Bb5/2 A5/2 G5/2 D5/2 Bb5/4 G5/4|A5/4 Eb5/2 D5/2 C5/4 F#4/4|A4/16~',80)
    x=kv('jazz',PI,m.ev,D);bs=andante(b,pr[:-1],g);bs.append((b.t(384),31,80,3.5))
    return mistura([(x,-20,.14,-.08),(bateria(b,D,g,.8),-24,.06,0),(baixo(bs,D,g,'acustico'),-21,.06,.04)],D,g,.9)
def balada():
    g=r(6);b=Bat('drummer7/session3/22',4,21,entra=8,sai=20);D=fim(b,20,5)
    P='D | A/C# | Bm7 | G | D/F# | G | Em7 | A |';pr=prog('D | A/C# | Bm7 | G |'+(P+P).replace('Em7 | A |','Em7 | Asus A |')+'D');vz=conduz([c for _,_,c in pr],57,74,65);m=Mao(b,g,.003)
    for (p,d,c),z in zip(pr,vz):
        k=grave(c,38);z=sorted(z);z4=(z+[z[0]+12])[:4];cr=min(1,p/16/12);m.nota(p,d-.6,k,66+14*cr)
        if p==320:m.bloco(p,24,[50,57,62,66,69],62,.06);break
        m.nota(p+(4 if d>8 else 2),d-6,k+7 if (k+7)%12 in{x%12 for x in z}|{(k+7)%12 if '/' not in c else -1} else k+12,54+10*cr)
        for i,j in enumerate([0,1,2,3] if d<16 else [0,1,2,3,2,1,2,1] if p//16%2 else [0,1,2,3,1,2,3,2]):m.nota(p+2*i,2.5,z4[j],60+16*cr+(8 if i in(0,3) else -5 if i%2 else 0))
    m.pedal([(p,p+d-.25) for p,d,_ in pr]);x=kv('bal',{**CP,'PianoMod2On':1,'PianoMod2Type':0,'PianoMod2Rate':.5,'PianoMod2Amount':.2},m.ev,D,m.cc)
    vl=Mao(b,g,-.2);mel='F#5/8 A5/6 G5/2|E5/12 C#5/4|D5/8 F#5/6 E5/2|B4/12 D5/4|A5/8 B5/4 A5/4|G5/10 F#5/2 E5/4|G5/8 F#5/4 E5/4|D5/8 E5/8|'
    frases(vl,64,' '.join(w+'~' if '/' in w else w for w in mel.replace('|',' | ').split())+'A5/8~ D6/6~ C#6/2~|C#6/12~ A5/4~|B5/8~ D6/6~ C#6/2~|B5/12~ G5/4~|F#5/8~ G5/4~ A5/4~|B5/10~ A5/2~ G5/4~|G5/8~ F#5/4~ E5/4~|D5/8~ C#5/8~|D5/16~',74)
    va=Mao(b,g,-.1);ce=Mao(b,g,-.05);v3=conduz([c for _,_,c in pr],52,66,59)
    for (p,d,c),z in zip(pr,v3):
        if p>=64:
            for k in sorted(z)[:2]:va.nota(p,d+.3,k,66)
            ce.nota(p,d+.2,grave(c,38),72)
    q=[(0,-8),(4,-7),(10,-3),(12,0),(18,1),(20,-3),(21,-8)];S=lambda nm,a,e:dinamica(kv(nm,AM(a),e.ev,D),b,q)
    bs=baixista(b,pr,g,82,8,20);bs.append((b.t(320),38,78,4))
    return mistura([(x,-20,.12,0),(S('b1','ViolinEnsSusVib',vl),-22.5,.3,-.12),(S('b2','ViolaEnsSusVib',va),-28,.3,.1),(S('b3','CelloEnsSusVib',ce),-27,.25,.15),(bateria(b,D,g,.6),-21,.08,0),(baixo(bs,D,g),-21,.02,0)],D,g,1.3)
def sintese():
    g=r(7);b=Bat('drummer7/session3/11',2,21,entra=4,sai=20);D=fim(b,20,5)
    P='Am9|Fmaj9|Dm9|E7b9|Am9|Fmaj9|Dm9|E7b13|';pr=prog('Am9|Fmaj9|Dm9|E7b9|'+P+P+'Am9');vz=conduz([c for _,_,c in pr],52,69,60);m=Mao(b,g,.006)
    acomp(m,pr,vz,['0/7 10/5<','0/5 6/2< 8/7','0/7 11/4<','0/6 8/7'],64,.006,0,20);m.bloco(320,24,vz[-1],56,.04);m.pedal([(p,p+d-.3) for p,d,_ in pr])
    x=kv('sinR',RH,m.ev,D,m.cc);pd=Mao(b,g,-.05)
    for (p,d,c),z in zip(pr,conduz([c for _,_,c in pr],55,74,65)):
        for k in z:pd.nota(p,d+.2,k,70)
    y=dinamica((kv('sinP',{**SN('Synth/Synth Pad/Super 12 Pad_CL 4.1'),'Attack':.3,'Release':1.2},pd.ev,D) if NORD else kv('sinP',dict(sec='Synth',OscMode=10,Waveform=0,OscCtrl=.5,FilterType=6,Cutoff=1100,Resonance=.08,Attack=.5,Release=1.2,FilterEnv=.1),pd.ev,D,ps=[(b.t(c*16),'Cutoff',1100+90*c) for c in np.arange(0,20,.25)])),b,[(0,-4),(4,-3),(12,0),(20,-2)])
    l=Mao(b,g,.012);q=lambda t:' '.join(w+'~' if '/' in w else w for w in t.replace('|',' | ').split())
    s='r/4 E5/8 D5/2 C5/2|A4/12 r/4|r/4 F5/6 E5/2 C5/4|B4/6 G#4/2 E5/8|A5/10 G5/2 E5/4|C5/4 D5/2 E5/6 r/4|F5/4 E5/2 D5/2 A5/8|G#5/6 E5/2 B4/6 r/2|'
    frases(l,64,q(s+'r/2 A5/2 C6/8 B5/2 A5/2|G5/4 E5/2 C5/6 r/4|D5/2 F5/2 A5/2 C6/6 A5/4|B5/6 G#5/2 E5/6 r/2|C6/10 B5/2 G5/4|A5/4 G5/2 E5/6 r/4|F5/3 E5/1 D5/4 C5/2 D5/2 F5/4|E5/6 D5/2 B4/8|A4/16'),86)
    e=sorted(l.ev);bd=[]
    for a,z,k,v in e:
        if z-a>.9:bd+=[(a+u,.028*np.sin(2*np.pi*5.1*(u-.35))*min(1,(u-.35)/.5)*(1 if u<z-a-.02 else 0)) for u in np.arange(.35,z-a,.012)]+[(z,0)]
    w=kv('sinL',dict(sec='Synth',Waveform=0,FilterType=2,Cutoff=1300,Resonance=.12,FilterEnv=.18,Attack=.02,Decay=.9,Sustain=.75,Release=.18,VoiceMode=2,Glide=.045,SynthDelayOn=1,SynthDelayTime=60000/83*.75,SynthDelayFeedback=.25,SynthDelayMix=.13),e,D,bends=bd)
    bs=baixista(b,pr,g,84,4,20);bs.append((b.t(320),33,80,4))
    return mistura([(x,-21,.12,0),(y,-26,.3,0),(w,-21.5,.22,0),(bateria(b,D,g,.6),-20.5,.06,0),(baixo(bs,D,g),-20.5,.02,0)],D,g,1.4)
def cinema():
    g=r(8);b=Livre(66,17,g);D=b.t(272)+5
    P='Dm | Bb | F | C/E | Gm | Dm/F | Bb | A |';pr=prog(P*2+'D');S=lambda a,d:' '.join(w+'~' if '/' in w else w for w in a.replace('|',' | ').split())
    pn=Mao(b,g)
    for (p,d,c),z in zip(pr,conduz([c for _,_,c in pr],57,74,65)):
        k=grave(c,38)
        if p==256:pn.bloco(p,16,[38,50,57,62,66,69],60,.08);break
        pn.nota(p,15,k,58);pn.nota(p,15,k-12 if k-12>=26 else k,50);z=sorted(z);q=(z+[z[0]+12])
        for i,j in enumerate([1,2,3,2,1,2,3,2]):pn.nota(p+2*i,2.4,q[min(j,len(q)-1)],50+10*(p>=128)+(6 if i in(2,6) else 0))
    pn.pedal([(p,p+d-.25) for p,d,_ in pr]);x=kv('cinP',{**PI,'PianoTimbre':2},pn.ev,D,pn.cc)
    v1=Mao(b,g,-.2);frases(v1,48,S('r/8 C5/4 E5/4|D5/12 F5/4|A5/12 G5/4|F5/8 D5/8|C#5/8 E5/8|F5/8 A5/6 G5/2|F5/8 D5/8|C5/8 F5/6 A5/2|G5/10 E5/6|D5/4 G5/4 Bb5/8|A5/8 F5/8|D6/10 C6/2 Bb5/4|A5/8 C#6/8|D6/16',0),72)
    v2=Mao(b,g,-.09);va=Mao(b,g,-.09);ce=Mao(b,g,-.08);cb=Mao(b,g,-.05);ho=Mao(b,g,-.03)
    for (p,d,c),z in zip(pr,conduz([c for _,_,c in pr],55,72,62)):
        z=sorted(z)
        if p>=32:va.nota(p,d+.4,z[0],64);va.nota(p,d+.4,z[1],62)
        if p>=128:v2.nota(p,d+.4,z[2],66);cb.nota(p,d+.3,grave(c,28),74);ho.nota(p,d,z[0]-12 if z[0]-12>=46 else z[0],70);ho.nota(p,d,z[1]-12 if z[1]-12>=46 else z[1],66)
        ce.nota(p,d+.3,grave(c,38),68)
    q=[(0,-10),(4,-6),(8,-4),(11,-1),(14,2),(15.5,1),(16,-1),(17,-8)];K=lambda nm,a,e:dinamica(kv(nm,AM(a),e.ev,D),b,q)
    return mistura([(x,-22,.25,0),(K('c1','ViolinEnsSusVib',v1),-20.5,.4,-.2),(K('c2','ViolinEnsSusVib',v2),-26,.4,-.05),(K('c3','ViolaEnsSusVib',va),-25,.4,.1),(K('c4','CelloEnsSusVib',ce),-23,.35,.2),(K('c5','ContrabassSusVB',cb),-25,.3,.15),(K('c6','FHornSus',ho),-27,.5,-.1)],D,g,2.2)
def solo(nm,arq,a,z,par,rt,env,sem=0):
    g=r(9);ev,cc=performance(arq,a,z);t0=min(e[0] for e in ev)-.15;ev=[(p-t0,q-t0,k,v) for p,q,k,v in ev];cc=[(max(0,t-t0),c,v) for t,c,v in cc];D=z-a-t0+3.5
    return mistura([(kv(nm,par,ev,D,cc),-20,env,0)],D,g,rt)
def noturno():return solo('not','2011/MIDI-Unprocessed_06_R3_2011_MID--AUDIO_R3-D3_05_Track05_wav.midi',0,64,PI,1.6,.18)
def preludio():return solo('pre','2014/MIDI-UNPROCESSED_16-18_R1_2014_MID--AUDIO_16_R1_2014_wav--1.midi',0,60,{**RH,'PianoMod2On':1,'PianoMod2Type':0,'PianoMod2Rate':.4,'PianoMod2Amount':.2},1.2,.15)
def orgao():
    g=r(10);import csv
    arq=next(l['midi_filename'] for l in csv.DictReader(open(REF+'maestro/maestro-v3.0.0/maestro-v3.0.0.csv')) if '914' in l['canonical_title'] and 'Toccata' in l['canonical_title'])
    ev,_=performance(arq,0,62);t0=min(e[0] for e in ev)-.15;ev=[(a-t0,max(z,a+.12)-t0,k,80) for a,z,k,v in ev];D=66-t0
    x=kv('o1',AM('OrganLoud'),[e for e in ev if e[2]>=36],D);p=[]
    for a,z,k,v in sorted(ev):
        if k<=50 and z-a>.35:p.append((a,z,k if k<=48 else k-12,80))
    ps=[(x,-20,.45,0)]
    if p:ps.append((kv('o2',AM('OrganLoudPedal'),[(a,z,max(36,k),v) for a,z,k,v in p],D),-25,.4,0))
    return mistura(ps,D,g,3.2)
if __name__=='__main__':
    os.makedirs('/tmp/novas',exist_ok=True)
    import musica
    # REVERB do KV por música: tipo (0 Booth, 1 Room, 2 Stage, 4 Hall, 5 Cathedral) e quantidade
    salas=dict(soul=(2,.16),samba=(1,.14),funk=(1,.1),gospel=(1,.16),jazz=(1,.14),balada=(4,.2),sintese=(4,.2),cinema=(4,.28),noturno=(4,.22),preludio=(2,.2),orgao=(5,.35))
    for a in sys.argv[1:]:
        musica.SALA=salas[a]
        x=globals()[a]();q=np.nonzero(np.abs(x).max(1)>.0008)[0][-1];x=x[:q+int(.3*SR)];x[-int(.8*SR):]*=np.linspace(1,0,int(.8*SR))[:,None];sf.write(f'/tmp/novas/{a}.wav',x,SR,subtype='PCM_24');print(a,'%.1f s'%(len(x)/SR),flush=True)
