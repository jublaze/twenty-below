"""Render the original score and effects offline. Python 3 with numpy, scipy and soundfile."""
from pathlib import Path
import numpy as np
import soundfile as sf
from scipy import signal
from functools import lru_cache

ROOT = Path(__file__).resolve().parents[1] / "client" / "sound"
ROOT.mkdir(parents=True,exist_ok=True)
SR=32000
TAU=np.pi*2
random=np.random.default_rng(44177)


def noise(t, lo, hi):
    sos=signal.butter(2,[lo,hi],fs=SR,btype="bandpass",output="sos")
    return signal.sosfilt(sos,random.normal(size=len(t))) / np.sqrt((hi-lo)*2/SR)


def times(sec):
    return np.arange(round(SR*sec))/SR


def hz(n):
    return 440*2**((n-69)/12)


@lru_cache(maxsize=220)
def tone(kind,n,length):
    f=hz(n)
    t=times(length)
    w=TAU*t
    at=1-np.exp(-t*220)
    fall=np.minimum(1,(length-t)*12)**2
    bend=np.sin(w*5.35)*(1-np.exp(-t*3))
    if kind in ('lute','harp','hammer','glass'):
        rate={'lute':3.6,'harp':1.9,'hammer':2.6,'glass':1.45}[kind]
        x=np.zeros_like(t)
        for h in range(1,14):
            if h*f>13000:break
            a=np.sin(h*.73)/h**1.12
            if kind=='glass' and h%2==0:a*=0.23
            z=h*(1+0.00004*h*h)
            x+=a*(np.sin(w*z*f)+.46*np.sin(w*z*f*1.0021))*np.exp(-rate*(1+h*.17)*t)
        x+=noise(t,1800,6800)*np.exp(-t*120)*.17
        if kind=='hammer':x+=.36*np.sin(w*f*3.94)*np.exp(-t*6)
        if kind=='glass':x+=.22*np.sin(w*f*2.73)*np.exp(-t*2)
        return x*at*fall
    if kind in ('bow','choir','horn','flute'):
        x=np.zeros_like(t)
        for delta in [-.0032,.0004,.003] if kind!='flute' else [0]:
            phase=w*f*(1+delta)+bend*f*.00082+.07*np.sin(w*2.08+random.random()*6)
            for h in range(1,19):
                if f*h>12000:break
                a={'bow':h**(-1.32),'horn':min(1,h*.65)*np.exp(-h*.48),
                   'choir':(.21+np.exp(-((f*h-710)/180)**2)+.45*np.exp(-((f*h-1210)/200)**2))/h,
                   'flute':.28**(h-1)}[kind]
                x+=np.sin(phase*h+random.random()*6)*a
        x+=noise(t,650,3000)*(.05 if kind=="flute" else .029)
        swell=np.sin(np.pi*t/length)**.65
        return x*(1-np.exp(-t*(35 if kind=="flute" else 7)))*fall*(.45+.55*swell)*(.98+.05*bend)/{'bow':2,'choir':.91,'horn':1.15,'flute':1}[kind]
    if kind=="bronze":
        return sum(a*np.sin(w*f*r)*np.exp(-t*b) for a,r,b in [(1,1,1.18),(.34,2.012,1.63),(.23,2.401,2.2),(.19,3.01,2.8),(.23,4.18,4.3),(.07,7.051,6)])*at*fall
    if kind in ("frame","deep","rim"):
        return (np.sin(w*f+11*(1-np.exp(-t*38)))+np.sin(w*f*1.55)*.28+noise(t,250,4300)*np.exp(-t*37)*.4)*np.exp(-t*{'deep':6,'frame':10,'rim':19}[kind])*at*fall
    if kind=='seed':return noise(t,4200,11000)*np.exp(-t*27)*at*fall
    raise ValueError(kind)


def finish(name,buf,tail,level=-18,loop=True):
    for k in range(2):
        impulse_t=times(tail)
        ir=noise(impulse_t,130,5100)*np.exp(-impulse_t*6.5/tail)*np.minimum(1,impulse_t*28)
        ir*=.29/np.linalg.norm(ir)
        for d,g in [(0.026,.16),(.072,.125),(.112,.11),(.231,.09)]:
            ir[int(SR*(d+.012*k))]+=g
        wet=signal.oaconvolve(buf[:,k],ir)
        buf[:,k]+=wet[:len(buf)]
        if loop:buf[:len(wet)-len(buf),k]+=wet[len(buf):]
    buf=signal.sosfilt(signal.butter(2,33,fs=SR,btype='highpass',output='sos'),buf,axis=0)
    buf*=10**(level/20)/np.sqrt(np.mean(buf**2))
    buf=.94*np.tanh(buf)
    with sf.SoundFile(ROOT/(name+".ogg"),'w',samplerate=SR,channels=2,format="OGG",subtype="VORBIS",compression_level=.56) as stream:
        for frame in range(0,len(buf),4096):
            stream.write(buf[frame:frame+4096])
    print(name, round(len(buf)/SR,1),round(np.max(np.abs(buf)),3),round(20*np.log10(np.sqrt(np.mean(buf**2))),2))


# Root, mode, metre, tempo, 8-bar harmony, four responding melodic phrases.
# Scale degrees count from zero. A dot holds the previous note, a dash rests.
TRACKS=[
 ("hearth",50,"dorian",6,154,[0,3,0,4,5,3,6,0],
  ["2.4 5.4 2.1 0..","1.2 4.. 3.2 1..","5.6 7.6 4.2 3.5","4.1 2.. 0.. -.."],"flute","lute"),
 ("bellworks",50,"minor",4,82,[0,0,5,3,0,2,6,4],
  ["4... -.2. 1... 0...","-... 23.. 5... 4...","0.1. 2.4. 6... 5...","4... -... 1... -..."],"horn","hammer"),
 ("cistern",48,"dorian",6,124,[0,4,3,0,2,5,3,4],
  ["4.. 5.. 2.. ...","1.2 4.. 0.. ...","2.. 4.6 7.. 6..","5.. 3.. 1.. -.."],"flute","harp"),
 ("ward",51,"phrygian",5,104,[0,1,5,0,3,1,6,0],
  ["0..1. 4.3..","2.... 1.0..","-..3. 4.5..","6..4. 1...."],"choir","glass"),
 ("forge",43,"minor",4,99,[0,5,3,4,0,2,1,4],
  ["0.0. 4..3","5... 4...","2.4. 5..6","3... 1..."],"horn","hammer"),
 ("choir",50,"minor",4,65,[0,2,5,3,0,4,5,6],
  ["4... 2...","5... 3...","2.4. 1...","0... ...."],"choir","glass"),
 ("duel",45,"phrygian",4,126,[0,1,0,5,3,1,6,0],
  ["0.40 1.31","4.32 5...","3.45 6.53","4.21 0..."],"horn","lute")
]


def score(i,cue):
    name,root,mode,meter,bpm,chords,phrases,lead,pluck=cue
    beat=60/bpm
    scale={'dorian':[0,2,3,5,7,9,10],'minor':[0,2,3,5,7,8,10],'phrygian':[0,1,3,5,7,8,10]}[mode]
    def pitch(d):return root+12*(d//7)+scale[d%7]
    count=[24,16,24,16,24,16,24][i]
    music=np.zeros((round(beat*meter*count*SR),2))
    def add(position,instrument,n,dur,volume,pan=0):
        start=round((position*beat+random.uniform(-.009,.009))*SR)%len(music)
        snd=tone(instrument,n,round(dur*beat,3))
        vec=volume*random.uniform(.91,1.06)*np.sqrt([1-pan,1+pan])
        end=min(len(music),start+len(snd))
        music[start:end]+=snd[:end-start,None]*vec
        if end-start<len(snd):music[:len(snd)-(end-start)]+=snd[end-start:,None]*vec
    for bar in range(count):
        section=bar//8
        c=chords[bar%8]
        p=bar*meter
        up=section%2
        pulse=[0,2,4,1,3,2] if i==0 else [0,4,7,2,4,9,4,2]
        # Chord changes are articulated by a cello and a bowed fifth.
        add(p,'bow',pitch(c-7 if c<4 else c-14),meter+.38,.286,-.07)
        add(p+.08,'bow' if i!=5 else 'choir',pitch(c-3),meter+.3,.103,.43)
        if up or i==5:
            add(p+.2,'choir' if i in [2,3,5] else 'bow',pitch(c+2),meter+.13,.105,-.47)
        for j in range(meter*(2 if i in [4,6] else 1)):
            if i in [1,3,5] and (j+bar)%3==1:continue
            offset=j/(2 if i in [4,6] else 1)
            k=pulse[(j+up*2)%len(pulse)]
            if i==0:k=[0,4,9,2,4,7][j]
            n=pitch(c+k+(7 if i in [2,5] else 0))
            add(p+offset,pluck,n,2.9 if i!=6 else 1.1,.21 if j else .33,(-.51 if j%2 else .32))
        if bar%2==0:
            phrase=phrases[(bar//2+2*up)%4].replace(" ","")
            for j,ch in enumerate(phrase):
                if not ch.isdigit():continue
                length=1
                while j+length<len(phrase) and phrase[j+length]=='.':length+=1
                degree=int(ch)+(7 if lead in ('flute','choir') else 0)
                add(p+j,lead,pitch(degree),length*.97,.34 if i!=5 else .48,.06)
                if section==2 or (up and i in [1,5]):
                    add(p+j+.48,'harp',pitch(degree+4),2.35,.19,-.48)
        if bar%4==0:add(p,'bronze',pitch(7 if i!=1 else 0),4.1,.185,.24)
        if i==2:add(p+3.41,'glass',pitch(c+11),3,.19,-.6)
        if i in [0,1,4,6]:
            add(p,'frame' if i==0 else 'deep',34 if i==0 else 31,1.62,.41 if i==0 else .59)
            if i in [0,4,6]:add(p+meter/2,'frame',40,1,.33,.14)
            if i in [4,6] or up and i==0:
                for t in range(meter):
                    add(p+t+.54,'seed',60,.44,.156,.49)
                add(p+meter-.5,'rim',53,.57,.27,-.32)
                if bar%4==3:
                    for j in range(3):add(p+meter-1+j/3,'frame',36+j*3,.61,.26+j*.09,-.22)
        if i==3 and bar%2:add(p+3,'bronze',pitch(11),2.5,.16,-.61)
    finish(name,music,[1.4,2.55,3.1,3.6,1.81,4,1.16][i])


def effect(name,events,sec):
    out=np.zeros((int(SR*sec),2))
    for inst,n,start,volume,dur in events:
        a=int(start*SR)
        if inst=='air':
            t=times(dur)
            data=noise(t,n,n*3.6)*np.sin(np.pi*t/dur)**2
        else:data=tone(inst,n,dur)
        out[a:a+len(data)]+=data[:,None]*volume*np.sqrt([1.17,.83] if a%3 else [.76,1.24])
    finish(name,out,1.25,-24,False)


if __name__=="__main__":
    for i,cue in enumerate(TRACKS):score(i,cue)
    effect('coins',[('bronze',n,j*.075,.78,.38) for j,n in enumerate([87,92,100,95])],1.4)
    effect('chain',[('air',1350,t,.19,.09) for t in [0,.08,.15,.27,.33]]+[('bronze',n,j*.08,.46,.33) for j,n in enumerate([72,80,72,68,67])]+[('deep',33,.32,.75,.65)],1.5)
    effect('water',[('glass',n,j*.122,.34,.39) for j,n in enumerate([81,73,80,85,92])]+[('air',685,.06,.17,.82)],1.7)
    effect('vow',[('harp',n,j*.143,.65,1.25) for j,n in enumerate([50,57,62,65,69,74])]+[('choir',62,.33,.24,1.6)],2.9)
    effect('parry',[('hammer',64,0,.7,.73),('air',1600,.01,.39,.11),('bronze',91,.04,.38,.46)],1.2)
    effect('fold',[('glass',n,j*.053,.55,.54) for j,n in enumerate([90,86,81,78,74,69,66,62,57,54,50])]+[('air',168,.05,.27,.75)],1.9)
    effect('feet',[('deep',38,0,.65,.32),('air',495,.008,.53,.084),('air',1770,.068,.18,.132)],.66)
    effect('blade',[('air',348,0,.45,.22),('air',1880,.09,.23,.15),('hammer',80,.16,.43,.53)],1.02)
    effect('impact',[('deep',35,0,.92,.38),('rim',56,.008,.74,.21),('air',655,.005,.53,.12)],.8)
    effect('ember',[('air',77,0,.5,.85),('air',1500,.03,.27,.51),('deep',29,.23,.73,.55),('bronze',76,.34,.21,.42)],1.65)
