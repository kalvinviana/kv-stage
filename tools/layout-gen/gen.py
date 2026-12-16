import os
H=[]
def a(x): H.append(x)
def lbl(x,y,t,w=None,align='left',size=10,color='#ffe9ea',weight=600):
    ws=f'width:{w}px;' if w else ''
    a(f'<div style="position:absolute;left:{x}px;top:{y}px;{ws}text-align:{align};font-size:{size}px;font-weight:{weight};letter-spacing:.4px;color:{color};white-space:nowrap;text-shadow:0 1px 0 rgba(0,0,0,.35)">{t}</div>')
def disp(x,y,w,h,t,size=12,align='left'):
    a(f'<div class="disp" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px;font-size:{size}px;justify-content:{"center" if align=="center" else "flex-start"}">{t}</div>')
def btn(x,y,w=48,h=22,led=None,ledx=None,ledy=None):
    a(f'<div class="btn" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px"></div>')
def led(x,y,on=True,c='r'):
    col={'r':'#ff2a2a','g':'#5dff5d'}[c]; off={'r':'#4a1010','g':'#123d12'}[c]
    cc=col if on else off
    a(f'<div style="position:absolute;left:{x}px;top:{y}px;width:7px;height:7px;border-radius:50%;background:{cc};box-shadow:{"0 0 7px "+cc+"," if on else ""}inset 0 1px 1px rgba(255,255,255,.45)"></div>')
def btnl(x,y,label,ledon=None,c='r',lab_below=True,w=48):
    btn(x,y,w)
    if lab_below:
        lbl(x-14,y+27,label,w=w+28-(10 if ledon is not None else 0),align='center')
        if ledon is not None: led(x+w+2,y+30,ledon,c)
def knob(cx,cy,size,rot,arc=None):
    o=size+18; arc=rot+135 if arc is None else arc
    a(f'<div style="position:absolute;left:{cx-o/2}px;top:{cy-o/2}px;width:{o}px;height:{o}px"><div class="ring" style="background:conic-gradient(from 225deg,#ff2a2a 0deg {arc}deg,#4a0b10 {arc}deg 270deg,transparent 270deg)"></div><div class="knob" style="left:9px;top:9px;width:{size}px;height:{size}px;transform:rotate({rot}deg)"><div class="ind" style="height:{max(8,size//3)}px"></div></div></div>')
def box(x,y,w,h,title=None):
    a(f'<div class="box" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px"></div>')
    if title:
        lbl(x,y-7,f'<span style="background:#b81c26;padding:0 6px;border-radius:3px">{title}</span>',w=w,align='center',size=11,weight=700,color='#fff')
def section(x,y,w,h):
    a(f'<div class="sec" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px"></div>')
def fader(x,top,bot,cap,meter=True,lit=0):
    a(f'<div class="ftrack" style="left:{x}px;top:{top}px;height:{bot-top}px"></div>')
    a(f'<div class="fcap" style="left:{x-15}px;top:{cap}px"></div>')
    if meter:
        n=int((bot-top)/12)
        for i in range(n):
            on = i < lit
            col = '#ff2a2a' if (on and i>=n-2) else ('#5dff5d' if on else '#111')
            a(f'<div style="position:absolute;left:{x+24}px;top:{bot-(i+1)*12+2}px;width:12px;height:8px;border-radius:1px;background:{col};box-shadow:inset 0 0 0 1px #000{",0 0 4px "+col if on else ""}"></div>')
def screen(x,y,w,h,lines):
    a(f'<div class="disp screen" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px;flex-direction:column;align-items:stretch;justify-content:flex-start;padding:10px 14px;gap:6px">{lines}</div>')
def secheader(x,y,w,name,onx,solox):
    lbl(x+14,y+10,name,size=19,weight=800,color='#fff')
    lbl(onx-58,y+14,'ON/OFF',size=10); led(onx-10,y+16,True); btn(onx,y+9,48,22)
    lbl(solox-40,y+14,'SOLO',size=10); led(solox-10,y+16,False); btn(solox,y+9,48,22)
def keyzone_oct(y,x0=828):
    disp(x0,y,26,20,'A0',11,'center'); lbl(x0+32,y+4,'KEY ZONE'); disp(x0+92,y,26,20,'C8',11,'center')
    btn(x0+162,y-1); disp(x0+218,y,68,20,'OCT:0'); btn(x0+292,y-1)

# ---------- PROGRAM SECTION ----------
section(8,8,568,338)
lbl(20,18,'KV STAGE',size=21,weight=800,color='#fff')
knob(87,98,56,-10); lbl(30,138,'MASTER LEVEL',w=115,align='center')
btn(16,163); disp(70,164,28,20,'0',12,'center'); btn(106,163); lbl(16,195,'TRANSPOSE',w=138,align='center')
btnl(16,214,'SETTINGS'); 
lbl(92,218,'TEMPO MD'); disp(90,234,66,20,'DAW')
btn(16,260); lbl(16,288,'M. EFX'); led(56,290,True)
lbl(92,264,'TEMPO (BPM)'); disp(90,280,66,20,'120')
btn(16,304); lbl(22,331,'PANIC')
lbl(82,308,'TAP'); btn(106,304)
screen(172,20,326,184,'<div style="display:flex;justify-content:space-between;font-size:20px"><span>◀&nbsp; Bank C</span><span>▶</span></div><div style="display:flex;justify-content:space-between;font-size:20px"><span>◀&nbsp; Royal Grand 3D</span><span>▶</span></div><div style="border-top:1px solid #555;margin:2px 0"></div><div style="font-size:12px">Piano: Royal Grand 3D XL</div><div style="font-size:12px">Synth: – – –</div><div style="font-size:12px">Organ: – – –</div><div style="text-align:right;font-size:12px;opacity:.6">⌕</div>')
box(170,214,330,126,'PROGRAM')
for r,yy in enumerate((246,297)):
    for c,xx in enumerate((180,244,308,372,436)):
        n=r*5+c+1
        lbl(xx+14,yy-4,str(n),size=10); led(xx+30,yy-1, n==1)
        btn(xx,yy+10)
for yy,t in ((24,'STORE'),(74,'LOAD'),(124,'YES/+'),(174,'NO/–'),(236,'SAVE PROG')):
    btnl(514,yy,t)

# ---------- PIANO ----------
section(588,8,602,338)
secheader(588,8,602,'PIANO',1000,1122)
a('<div style="position:absolute;left:588px;top:48px;width:602px;height:1px;background:rgba(255,255,255,.25)"></div>')
lbl(612,72,'PNO A',size=12,weight=700); lbl(690,72,'PNO B',size=12,weight=700)
fader(620,92,228,96,lit=7); fader(698,92,228,130,lit=4)
btnl(613,238,'ON/OFF',True); btnl(690,238,'ON/OFF',True)
btnl(613,292,'SELECT',True,'g'); btnl(690,292,'SELECT',False,'g')
screen(756,74,238,112,'<div class="hl" style="display:flex;justify-content:space-between;font-size:17px"><span>◀</span><span>Royal Grand 3D</span><span>▶</span></div><div style="display:flex;justify-content:space-between;font-size:14px;background:#e8e8e8;color:#000;padding:1px 6px;border-radius:2px;text-shadow:none"><span>◀</span><span>Royal Grand 3D XL</span><span>▶</span></div><div style="text-align:center;font-size:14px">– – –</div>')
btnl(1006,76,'SAVE/+'); btnl(1006,126,'DEL/–')
box(1082,74,104,112); lbl(1082,80,'PAN',w=104,align='center'); lbl(1082,96,'C',w=104,align='center',size=9); knob(1134,128,40,0); lbl(1100,150,'L',size=9); lbl(1160,150,'R',size=9); lbl(1082,170,'PAN',w=104,align='center')
keyzone_oct(203,812)
lbl(842,280,'KB TOUCH'); disp(840,293,72,20,'MEDIUM')
lbl(1012,226,'TIMBRE'); disp(1006,240,68,20,'MID')
lbl(1092,226,'DYN COMP'); disp(1090,240,68,20,'OFF')
lbl(1006,280,'ACOUSTICS'); disp(1006,294,68,20,'STR RES',10)
lbl(1100,282,'UNISON'); disp(1090,296,68,20,'0')

# ---------- SYNTH ----------
section(8,356,1182,362)
secheader(8,356,560,'SYNTH',388,518)
a('<div style="position:absolute;left:8px;top:396px;width:1182px;height:1px;background:rgba(255,255,255,.25)"></div>')
keyzone_oct(372,828)
for i,(x,cap,lit) in enumerate(((55,552,8),(130,438,0),(207,438,0))):
    lbl(x-8,424,'SYN '+'ABC'[i],size=12,weight=700)
    fader(x,446,580,cap,lit=lit)
    btnl(x-10,594,'ON/OFF',i==0); btnl(x-10,648,'SELECT',i==0,'g')
screen(270,420,272,142,'<div style="display:flex;justify-content:space-between;font-size:17px"><span>◀</span><span>Synth Init</span><span>▶</span></div><div style="display:flex;justify-content:space-between;font-size:13px;background:#e8e8e8;color:#000;padding:1px 6px;border-radius:2px;text-shadow:none"><span>◀</span><span>Saw</span><span>▶</span></div><div style="font-size:13px">– – –</div><div style="font-size:13px">– – –</div>')
btnl(557,422,'SAVE/+'); btnl(557,472,'DEL/–')
lbl(558,528,'MODE'); disp(556,542,70,20,'Analog')
box(664,408,78,112); lbl(664,414,'PAN',w=78,align='center'); lbl(664,428,'C',w=78,align='center',size=9); knob(703,460,36,0); lbl(664,502,'PAN',w=78,align='center')
box(752,410,172,64,'VOICE'); lbl(764,422,'TYPE'); disp(764,438,66,20,'POLY'); lbl(842,422,'GLIDE'); disp(842,438,66,20,'0.0')
lbl(844,484,'UNISON'); disp(842,498,66,20,'OFF')
lbl(852,534,'AMP ENV'); btn(852,548)
box(936,408,236,182,'ARPEGGIATOR / GATE')
lbl(956,434,'ARP'); led(980,436,False); btn(950,450)
lbl(950,484,'KB HLD'); led(992,486,False); btn(950,500)
for (x,y,t,v) in ((1010,434,'MODE','Arp'),(1090,434,'RANGE','1 oct'),(1010,484,'RATE/TIME','120 bpm'),(1090,484,'DIRECTION','UP'),(1010,534,'PATTERN','– –'),(1090,534,'PTRN LNGTH','8')):
    lbl(x,y,t); disp(x,y+14,70,20,v)
box(936,596,236,114,'VIBRATO')
lbl(950,612,'ON/OFF'); led(992,614,False); btn(950,626)
for (x,y,t,v) in ((1010,612,'SELECTOR','none'),(1090,612,'RATE','5.4 Hz'),(1010,660,'AMOUNT','5.0'),(1090,660,'DLY TIME','0.2 sec')):
    lbl(x,y,t); disp(x,y+14,70,20,v)
box(272,596,166,114,'LFO')
for (x,y,t,v) in ((282,614,'WAVEFORM','triangle'),(358,614,'MOD AMT','0 cent'),(282,660,'RATE/TIME','6.0 Hz'),(358,660,'DIRECTION','PITCH')):
    lbl(x,y,t); disp(x,y+14,70,20,v,11)
box(450,596,232,114,'OSCILLATORS')
for (x,y,t,v) in ((460,614,'WAVEFORM','Saw'),(538,614,'PITCH/SMP','+0 semi'),(460,660,'OSC CTRL','0.0'),(538,660,'ENV AMT','0.0')):
    lbl(x,y,t); disp(x,y+14,70,20,v,11)
lbl(616,614,'ENVELOPE'); btn(618,628)
box(694,596,232,114,'FILTER')
for (x,y,t,v) in ((704,614,'TYPE','LP24'),(782,614,'ENV AMT','0.0'),(704,660,'CUT-OFF','20 kHz'),(782,660,'RES/HP','0.0')):
    lbl(x,y,t); disp(x,y+14,70,20,v,11)
lbl(860,614,'ENVELOPE'); btn(862,628)
lbl(862,660,'ON/OFF'); led(902,662,False); btn(862,676)

# ---------- ORGAN ----------
section(8,728,1182,346)
secheader(8,728,560,'ORGAN',388,518)
a('<div style="position:absolute;left:8px;top:768px;width:1182px;height:1px;background:rgba(255,255,255,.25)"></div>')
keyzone_oct(744,828)
for i,(x,cap,lit) in enumerate(((55,925,0),(130,805,0))):
    lbl(x-8,794,'ORG '+'AB'[i],size=12,weight=700)
    fader(x,816,950,cap,lit=lit)
    btnl(x-8,964,'ON/OFF',False); btnl(x-8,1018,'SELECT',i==0,'g')
screen(190,794,238,114,'<div style="display:flex;justify-content:space-between;font-size:17px"><span>◀</span><span>Organ Init</span><span>▶</span></div><div style="display:flex;justify-content:space-between;font-size:13px;background:#e8e8e8;color:#000;padding:1px 6px;border-radius:2px;text-shadow:none"><span>◀</span><span>B3 888000000</span><span>▶</span></div><div style="text-align:center;font-size:13px">– – –</div>')
btnl(440,796,'SAVE/+'); btnl(440,850,'DEL/–')
lbl(520,800,'MODEL'); disp(518,814,68,20,'B3')
box(598,804,78,108); lbl(598,810,'PAN',w=78,align='center'); lbl(598,824,'C',w=78,align='center',size=9); knob(637,856,36,0); lbl(598,894,'PAN',w=78,align='center')
box(194,934,164,124,'PERCUSSION')
lbl(204,950,'ON/OFF'); led(246,952,False); btn(204,964)
lbl(282,950,'VOLUME'); disp(282,964,68,20,'Soft')
lbl(204,1004,'DECAY'); disp(204,1018,68,20,'Fast')
lbl(282,1004,'HARMONIC'); disp(282,1018,68,20,'Second')
box(362,934,80,124,'VIB/CHO')
lbl(374,950,'ON/OFF'); led(416,952,False); btn(374,964)
lbl(374,1004,'TYPE'); disp(368,1018,68,20,'C3')
box(466,926,184,132,'ROTARY SPEAKER')
btn(490,948); lbl(484,978,'ON/OFF'); led(526,980,False)
lbl(566,946,'DRIVE'); disp(564,960,68,20,'0.0')
lbl(566,1000,'TRANSITION'); disp(564,1014,68,20,'1800 ms')
btn(490,1008); lbl(472,1038,'SLOW'); led(504,1040,True); lbl(514,1038,'FAST'); led(542,1040,False)
pulls=[8,8,8,0,0,0,0,0,0]
names=["16'","5⅓'","8'","4'","2⅔'","2'","1⅗'","1⅓'","1'"]
for i in range(9):
    x=690+i*56
    lbl(x-6,800,names[i],w=48,align='center',size=10)
    a(f'<div class="ftrack" style="left:{x+9}px;top:824px;height:216px;width:8px"></div>')
    top=826+pulls[i]*14
    col = '#7a4a2a' if i<2 else ('#f2f2f2' if i<5 else '#202020')
    a(f'<div style="position:absolute;left:{x-2}px;top:820px;width:30px;height:{top-820+20}px;border-radius:0 0 4px 4px;background:linear-gradient(90deg,rgba(0,0,0,.4),rgba(255,255,255,.28) 40%,rgba(0,0,0,.4)),{col};box-shadow:0 4px 6px rgba(0,0,0,.6),inset 0 -3px 0 rgba(0,0,0,.35)"></div>')
    for k in range(8):
        on = k < pulls[i]
        a(f'<div style="position:absolute;left:{x+31}px;top:{828+k*14}px;width:11px;height:10px;border-radius:1px;background:{"#ff2a2a" if on else "#160606"};box-shadow:inset 0 0 0 1px #000{",0 0 4px #ff2a2a" if on else ""};font:8px/10px Inter;color:{"#fff" if on else "#555"};text-align:center">{k+1}</div>')
    lbl(x-6,1046,names[i],w=48,align='center',size=10)

# ---------- KEYBOARD ----------
a('<div class="sec" style="left:8px;top:1084px;width:1182px;height:142px"></div>')
for x in (18,56):
    a(f'<div style="position:absolute;left:{x}px;top:1098px;width:28px;height:116px;border-radius:14px;border:1px solid #000;background:repeating-linear-gradient(180deg,#2a2a2a 0 3px,#0e0e0e 3px 6px),#111;box-shadow:inset 6px 0 8px rgba(0,0,0,.8),inset -6px 0 8px rgba(0,0,0,.8),0 0 0 4px #0a0a0a"></div>')
kx,kw,nw=96,1086,52
a(f'<div style="position:absolute;left:{kx-2}px;top:1092px;width:{kw+4}px;height:128px;background:#050505;border-top:6px solid #7a0c12;border-radius:3px"></div>')
ww=kw/nw
for i in range(nw):
    a(f'<div style="position:absolute;left:{kx+i*ww:.2f}px;top:1098px;width:{ww-1.5:.2f}px;height:120px;background:linear-gradient(180deg,#d9d9d9 0%,#fff 12%,#f4f4f4 85%,#cfcfcf 100%);border-radius:0 0 3px 3px;box-shadow:inset -1px 0 0 #bbb"></div>')
for i in range(nw-1):
    if i%7 in (0,2,3,5,6):
        a(f'<div style="position:absolute;left:{kx+(i+1)*ww-ww*0.32:.2f}px;top:1098px;width:{ww*0.62:.2f}px;height:74px;background:linear-gradient(180deg,#000 0%,#2a2a2a 80%,#444 88%,#111 100%);border-radius:0 0 3px 3px;box-shadow:0 3px 4px rgba(0,0,0,.7)"></div>')

# ---------- EFFECTS COLUMN ----------
X=1202; W=326
section(X,8,W,1218)
lbl(X+16,18,'EFFECTS',size=19,weight=800,color='#fff'); lbl(X+W-130,22,'ON/OFF',size=10); led(X+W-82,24,True); btn(X+W-68,17)
a(f'<div style="position:absolute;left:{X}px;top:48px;width:{W}px;height:1px;background:rgba(255,255,255,.25)"></div>')
for i,t in enumerate(('MASTER','PIANO','SYNTH','ORGAN')):
    x=X+14+i*76
    lbl(x,60,t,w=70,align='center'); led(x+31,76,i==1); btn(x+11,88)
lbl(X+16,124,'LAYER SLCT'); disp(X+100,120,70,20,'A'); lbl(X+190,124,'MIDI TRIG'); disp(X+256,120,56,20,'OFF')
units=[('MOD 1','TREM',False,[('RATE',-40),('AMOUNT',0)]),
       ('MOD 2','CHORUS 1',True,[('RATE',-60),('AMOUNT',20)]),
       ('AMP SIM / EQ','SMALL',False,[('DRIVE',-90),('BASS',0),('MID',0),('TREBLE',0)]),
       ('COMP','FAST',False,[('AMOUNT',-30)]),
       ('DELAY','1/8 PING',False,[('TIME',10),('FEEDB',-40),('MIX',-80)]),
       ('REVERB','HALL 1',True,[('MIX',-20),('TONE',30)])]
y=156
for t,typ,on,ks in units:
    h=170
    a(f'<div class="unit" style="left:{X+12}px;top:{y}px;width:{W-24}px;height:{h-12}px"></div>')
    led(X+24,y+14,on); lbl(X+38,y+10,t,size=13,weight=800,color='#fff')
    lbl(X+W-154,y+12,'TYPE',size=9); disp(X+W-118,y+8,94,20,typ,11)
    btn(X+24,y+34,40,20); lbl(X+70,y+38,'ON/OFF',size=9)
    if t=='DELAY': btn(X+160,y+34,40,20); lbl(X+206,y+38,'TAP',size=9)
    n=len(ks); span=(W-48)/n
    for j,(kn,r) in enumerate(ks):
        cx=X+24+span*j+span/2
        knob(cx,y+98,40,r)
        lbl(cx-40,y+132,kn,w=80,align='center')
    y+=h+8

body="\n".join(H)
css='''
.sec{position:absolute;box-sizing:border-box;border-radius:8px;border:1px solid #000;background:repeating-linear-gradient(90deg,rgba(255,255,255,.025) 0 1px,transparent 1px 3px),linear-gradient(180deg,#d82e38 0%,#c41f29 40%,#ad1720 100%);box-shadow:inset 0 1px 0 rgba(255,255,255,.3),inset 0 -2px 0 rgba(0,0,0,.25),0 8px 16px rgba(0,0,0,.55)}
.box{position:absolute;box-sizing:border-box;border:1px solid rgba(255,255,255,.35);border-radius:6px;box-shadow:inset 0 1px 3px rgba(0,0,0,.25)}
.unit{position:absolute;box-sizing:border-box;border-radius:7px;background:linear-gradient(180deg,#b81b24,#9c121a);box-shadow:inset 0 2px 4px rgba(0,0,0,.35),0 1px 0 rgba(255,255,255,.2)}
.disp{position:absolute;box-sizing:border-box;display:flex;align-items:center;padding:0 6px;border-radius:3px;background:linear-gradient(168deg,rgba(255,255,255,.07) 0 30%,transparent 30%),#050505;border:1px solid #000;box-shadow:inset 0 2px 4px #000,0 1px 0 rgba(255,255,255,.3);font-family:'JetBrains Mono',monospace;color:#f2f2f2;text-shadow:0 0 6px rgba(255,255,255,.45);white-space:nowrap;overflow:hidden}
.screen{border-radius:6px;font-family:'JetBrains Mono',monospace}
.btn{position:absolute;box-sizing:border-box;border-radius:5px;border:1px solid #000;background:linear-gradient(180deg,#444 0%,#1a1a1a 55%,#0d0d0d 100%);box-shadow:inset 0 1px 0 rgba(255,255,255,.25),0 3px 4px rgba(0,0,0,.6)}
.ftrack{position:absolute;width:8px;border-radius:4px;background:#050505;box-shadow:inset 0 2px 3px #000,0 1px 0 rgba(255,255,255,.25)}
.fcap{position:absolute;width:38px;height:24px;border-radius:3px;background:linear-gradient(180deg,#fafafa 0%,#c4c4c4 42%,#6d6d6d 50%,#b5b5b5 58%,#e0e0e0 100%);box-shadow:0 4px 6px rgba(0,0,0,.65);border:1px solid #333}
.ring{position:absolute;inset:0;border-radius:50%;-webkit-mask:radial-gradient(circle,transparent 62%,#000 63%,#000 74%,transparent 75%),repeating-conic-gradient(from 225deg,#000 0 7deg,transparent 7deg 10deg);-webkit-mask-composite:source-in;mask:radial-gradient(circle,transparent 62%,#000 63%,#000 74%,transparent 75%) intersect,repeating-conic-gradient(from 225deg,#000 0 7deg,transparent 7deg 10deg);filter:drop-shadow(0 0 2px rgba(255,40,40,.6))}
.knob{position:absolute;box-sizing:border-box;border-radius:50%;border:1px solid #000;background:repeating-conic-gradient(from 0deg,#1a1a1a 0 4deg,#0a0a0a 4deg 8deg);box-shadow:0 0 0 2px #050505,0 5px 7px rgba(0,0,0,.7)}
.knob::before{content:"";position:absolute;inset:16%;border-radius:50%;background:radial-gradient(circle at 38% 30%,#8a8a8a 0%,#3a3a3a 35%,#141414 80%);box-shadow:inset 0 1px 1px rgba(255,255,255,.35),0 1px 2px rgba(0,0,0,.8)}
.ind{position:absolute;left:50%;top:3px;width:3px;margin-left:-1.5px;border-radius:2px;background:#fff;box-shadow:0 0 3px rgba(255,255,255,.7)}
'''
BW,BH=1540,1236
board=f'<div style="position:relative;width:{BW}px;height:{BH}px;box-sizing:border-box;background:linear-gradient(90deg,#2a1a10 0,#4a2c18 6px,#141414 8px,#141414 calc(100% - 8px),#4a2c18 calc(100% - 6px),#2a1a10 100%);font-family:Inter,system-ui,sans-serif;overflow:hidden">\n{body}\n</div>'
fonts='<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700;800&family=JetBrains+Mono:wght@500&display=swap">'
dc=f'''<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>KV Stage – painel</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
{fonts}
<style>
body{{margin:0}}
{css}
</style>
</helmet>
{board}
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{{"$preview":{{"width":{BW},"height":{BH}}}}}'>
class Component extends DCLogic {{
  renderVals() {{ return {{}}; }}
}}
</script>
</body>
</html>
'''
open('/home/claude/kvdesign/project/Main.dc.html','w').write(dc)
standalone=f'''<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>KV Stage – painel (esboço editável)</title>
<!-- Esboço do painel do KV Stage, {BW} x {BH}. Cada peça tem posição fixa (left/top em pixels): mude os números para mover.
     Vermelho do painel: #d82e38 / #c41f29 / #ad1720. LEDs: #ff2a2a. Telas: #050505. -->
{fonts}
<style>
html{{background:#0a0a0a}}body{{margin:0;display:flex;justify-content:center;padding:20px 0}}
{css}
</style>
</head>
<body>
{board}
</body>
</html>
'''
os.makedirs('/home/claude/kvexport',exist_ok=True)
open('/home/claude/kvexport/KV Stage - painel.html','w').write(standalone)
print(len(H))
