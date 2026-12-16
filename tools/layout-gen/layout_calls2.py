# ---------- PROGRAM SECTION ----------
section(8,8,568,338)
lbl(20,18,'KV STAGE',size=21,weight=800,color='#fff')
knob(87,98,56,-10,id='MasterLevel'); lbl(30,138,'MASTER LEVEL',w=115,align='center')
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
box(1082,74,104,112); lbl(1082,80,'PAN',w=104,align='center'); lbl(1082,96,'C',w=104,align='center',size=9); knob(1134,128,40,0,id='Piano_Pan'); lbl(1100,150,'L',size=9); lbl(1160,150,'R',size=9); lbl(1082,170,'PAN',w=104,align='center')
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
box(664,408,78,112); lbl(664,414,'PAN',w=78,align='center'); lbl(664,428,'C',w=78,align='center',size=9); knob(703,460,36,0,id='Synth_Pan'); lbl(664,502,'PAN',w=78,align='center')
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
box(598,804,78,108); lbl(598,810,'PAN',w=78,align='center'); lbl(598,824,'C',w=78,align='center',size=9); knob(637,856,36,0,id='Organ_Pan'); lbl(598,894,'PAN',w=78,align='center')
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
    col = '#7a4a2a' if i<2 else ('#f2f2f2' if i<5 else '#202020')
    drawbar(x,col,pulls[i],i)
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
    lbl(x,60,t,w=70,align='center'); led(x+31,76,i==1,id='Focus_'+t.title()+'_Led'); btn(x+11,88,id='Focus_'+t.title())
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
    led(X+24,y+14,on,id=fxid(t)+'_Led'); lbl(X+38,y+10,t,size=13,weight=800,color='#fff')
    lbl(X+W-154,y+12,'TYPE',size=9); disp(X+W-118,y+8,94,20,typ,11)
    btn(X+24,y+34,40,20,id=fxid(t)+'_OnOff'); led(X+68,y+15,on,id=fxid(t)+'_Led') if False else None; lbl(X+70,y+38,'ON/OFF',size=9)
    if t=='DELAY': btn(X+160,y+34,40,20,id='Delay_Tap'); lbl(X+206,y+38,'TAP',size=9)
    n=len(ks); span=(W-48)/n
    for j,(kn,r) in enumerate(ks):
        cx=X+24+span*j+span/2
        knob(cx,y+98,40,r,id=fxid(t)+'_'+kn.title().replace(' ',''))
        lbl(cx-40,y+132,kn,w=80,align='center')
    y+=h+8

