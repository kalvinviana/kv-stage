"""programas.txt + ganhos.json -> hise/Scripts/KVPresets.js e a lista de docs/programas-de-fabrica.md
uso: python3 tools/programas/gerar.py
programas.txt: "## BANCO", depois 10 linhas "Nome; [bpm N;] seções; dica". Seções separadas por |, camadas por " / ".
~0.6 = volume da camada; som=Nome_Do_Som; db:888000000 = registros; hall:0.2, chorus:0.5:0.3... = efeitos."""
import json,re,os,sys
D=os.path.dirname(os.path.abspath(__file__)); R=D+'/../../'
P={p['name']:p for p in json.load(open(R+'tools/kv-nord/params.json'))}
g=json.load(open(D+'/ganhos.json')) if os.path.exists(D+'/ganhos.json') else {}
M1=["trem","pan","ring","wah","awah","pump","suitcase"];M2=["chorus","flanger","phaser","vibe","spin","ensemble","detune"]
AMP=["small","jc","twin","rotary","lp","hp","pedal"];REV=["booth","room","stage","spring","hall","cathedral"]
SEC={'pno':'Piano','syn':'Synth','org':'Organ'}
def fx(sec,tok,bpm):
    n,*a=tok.split(':'); a=[float(x) for x in a]; G=lambda i,d:a[i] if i<len(a) else d
    r=lambda *kv:{sec+k:v for k,v in kv}
    if n in M1: return r(('Mod1On',1),('Mod1Type',M1.index(n)),('Mod1Rate',G(0,4)),('Mod1Amount',G(1,.5)))
    if n in M2: return r(('Mod2On',1),('Mod2Type',M2.index(n)),('Mod2Rate',G(0,.7)),('Mod2Amount',G(1,.4)))
    if n in AMP: return r(('AmpOn',1),('AmpType',AMP.index(n)),('Drive',G(0,.3)))
    if n in REV: return r(('ReverbOn',1),('ReverbType',REV.index(n)),('ReverbMix',G(0,.25)),*([('ReverbColor',G(1,0))] if len(a)>1 else []))
    if n=='delay': return r(('DelayOn',1),('DelayTime',round(G(0,.75)*60000/bpm)),('DelayFeedback',G(1,.35)),('DelayMix',G(2,.25)),*([('DelayPingPong',1)] if G(3,1) else []))
    if n=='comp': return r(('CompOn',1),('CompAmount',G(0,.5)),*([('CompFast',1)] if G(1,0) else []))
    if n=='rig': return r(('RigOn',1),('RigPreType',G(0,1)),('RigPreDrive',G(1,.3)),('RigAmpType',G(2,1)),('RigAmpGain',G(3,.25)),('RigMicType',G(4,1)))
    if n=='fita': return {'TapeOn':1,'TapeDrive':G(0,2)}
    if n=='trafo': return {'TrafoOn':1,'TrafoDrive':G(0,2)}
    raise SystemExit('efeito '+tok)
src=open(R+'hise/Scripts/KVMotor.js').read()
LP=set(re.findall(r'"(\w+)"',src[src.index('const var SYN_LAYER_P'):src.index('const var ORG_LAYER_P')]))
OP=set(re.findall(r'"(\w+)"',src[src.index('const var ORG_LAYER_P'):src.index('inline function layerName')]))
num=lambda x:('%.4f'%x).rstrip('0').rstrip('.')
def chk(k,v):
    if k not in P: raise SystemExit('parametro '+k)
    if not P[k]['min']<=v<=P[k]['max']: raise SystemExit(f'faixa {k}={v}')
obj=lambda d:'{'+', '.join(f'{k}: {num(v)}' for k,v in d.items())+'}'
banks=[];tot=0
for ln in open(D+'/programas.txt'):
    ln=ln.strip()
    if not ln or (ln[0]=='#' and ln[1]!='#'): continue
    if ln.startswith('##'): banks.append((ln[3:],[])); continue
    f=[x.strip() for x in ln.split(';')]; nome=f.pop(0); bpm=120.; p={}
    if f[0].startswith('bpm'): bpm=float(f.pop(0).split()[1]); p['TempoBpm']=bpm
    body=f.pop(0); u='; '.join(f)
    gp=g.get(nome,1.0); lay={'syn':[],'org':[]}
    secs=[s.strip() for s in body.split('|')]; on={s[:3] for s in secs}
    for s in secs:
        sec=s[:3]; S_=SEC[sec]
        for li,l in enumerate(s[3:].split(' / ')):
            v={};rel=1.0;som=None
            for t in l.split():
                if t[0]=='~': rel=float(t[1:]);continue
                if t.startswith('som='): som=t[4:].replace('_',' ');continue
                if t.startswith('db:') :
                    for i,c in enumerate(t[3:]): v['Drawbar%d'%(i+1)]=int(c)
                    continue
                if '=' in t:
                    k,x=t.split('=');x=float(x)
                    (v if (sec=='syn' and k in LP) or (sec=='org' and k in OP) else p)[k]=x
                else: p.update(fx(S_,t,bpm))
            for k in v: chk(k,v[k])
            G=round(min(1.4,rel*gp),3)
            if sec=='pno': p['PianoLayerAGain']=G
            else: lay[sec].append((som,v,G))
    q={}
    if 'pno' not in on: q['PianoOn']=0
    if 'syn' in on: q['SynthOn']=1
    if 'org' in on: q['OrganOn']=1
    q.update(p)
    for k in q: chk(k,q[k])
    q={k:v for k,v in q.items() if abs(v-P[k]['def'])>1e-9}
    s=f'{{nome: "{nome}", u: "{u}", p: {obj(q)}'
    for sec in ('syn','org'):
        if lay[sec]: s+=f', {sec}: ['+', '.join('{'+(f'som: "{a}", ' if a else '')+f'g: {num(G)}, v: {obj(v)}}}' for a,v,G in lay[sec])+']'
    banks[-1][1].append(s+'}');tot+=1
for b,l in banks: assert len(l)==10,(b,len(l))
cab=open(D+'/cabecalho.js').read(); rod=open(D+'/abrir.js').read()
open(R+'hise/Scripts/KVPresets.js','w').write(cab+'const var KV_FAB = [\n'+',\n'.join(f'\t{{nome: "{b}", progs: [\n\t\t'+',\n\t\t'.join(l)+'\n\t]}' for b,l in banks)+'\n];\n'+rod)
print(len(banks),tot)

f=R+'docs/programas-de-fabrica.md'; d=open(f).read(); a,z='<!-- lista:inicio -->','<!-- lista:fim -->'
L=[];pega=lambda k,x:re.search(k+': "([^"]*)"',x)[1]
for i,(b,l) in enumerate(banks):
    L+=[f'### K{i+1} {b}','','| | Programa | O que ouvir |','|---|---|---|']
    L+=[f'| {n+1} | {pega('nome',x)} | {pega('u',x)} |' for n,x in enumerate(l)]+['']
open(f,'w').write(d[:d.index(a)+len(a)]+'\n\n'+'\n'.join(L)+'\n'+d[d.index(z):])
