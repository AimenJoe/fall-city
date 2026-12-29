"""python3 tools/hook_art/atlas.py (numpy, scipy, pillow). 배경과 문지기, 갈고리만 묶는다."""
from pathlib import Path
import random, math
import numpy as np
from scipy import ndimage as nd
from PIL import Image, ImageDraw

rng=np.random.default_rng(7); random.seed(7)
out = {name: (Image.open(Path(__file__).with_name(name + '.png')).convert('RGBA'), pivot)
       for name, pivot in [('needle', (73.2, 5.7)), ('guard_arm', (161.7, 111.3)), ('guard', (164.6, 344.0))]}
out['guard_shoulder']=(-40.9, -273.7)
# ---- 벽
P=96
def noise(w,h,cells,seed):
    r=np.random.default_rng(seed); g=r.random((cells,cells)); g=np.pad(g,((0,1),(0,1)),mode='wrap')
    y=np.linspace(0,cells,h,endpoint=False); x=np.linspace(0,cells,w,endpoint=False)
    yi=y.astype(int);xi=x.astype(int);fy=(y-yi)[:,None];fx=(x-xi)[None]; fy=fy*fy*(3-2*fy);fx=fx*fx*(3-2*fx)
    a=g[yi][:,xi];b=g[yi][:,xi+1];c_=g[yi+1][:,xi];d=g[yi+1][:,xi+1]
    return (a*(1-fx)+b*fx)*(1-fy)+(c_*(1-fx)+d*fx)*fy
def paint(n,rows,per,base,var,gap,seed,light=.16,jit=0):
    """n칸 정사각의 이어지는 돌담"""
    W=n*P; H=W; r=random.Random(seed)
    img=np.zeros((H,W,3)); img[:]=np.array(base)*.42
    rh=H/rows
    tex=.5*noise(W,H,48,seed)+.3*noise(W,H,96,seed+1)+.2*noise(W,H,16,seed+2)-.5
    strokes=nd.gaussian_filter(np.random.default_rng(seed+3).standard_normal((H,W)),(.7,5),mode='wrap'); strokes/=strokes.std()
    yy,xx=np.mgrid[0:H,0:W]
    for j in range(rows):
        bw=W/per; off=(j%2)*bw/2
        for i in range(per):
            x0=i*bw+off+r.uniform(-jit,jit); w=bw; 
            tone=1+r.uniform(-var,var); hue=np.array([1+r.uniform(-.04,.04),1,1+r.uniform(-.04,.04)])
            dx=(xx-x0)%W; dy=yy-j*rh
            g=gap; rad=9
            qx=np.abs(dx-w/2)-(w/2-g-rad); qy=np.abs(dy-rh/2)-(rh/2-g-rad)
            sd=np.hypot(np.maximum(qx,0),np.maximum(qy,0))+np.minimum(np.maximum(qx,qy),0)-rad+tex*5
            ins=np.clip(-sd+.5,0,1)*((dx<w)&(dy>=0)&(dy<rh))
            hi=np.clip(1-(dy-g)/10,0,1)*light*1.6; lo=np.clip(1-(rh-g-dy)/12,0,1)*light*1.5; le=np.clip(1-(dx-g)/8,0,1)*light*.7
            shade=tone*(1+tex*.34+strokes*.028+hi-lo+le)
            colr=np.array(base)*hue*shade[...,None]
            rim=np.clip(1-np.abs(sd+1.2)/1.6,0,1)[...,None]*.55
            colr=colr*(1-rim)+np.array(base)*.28*rim
            img=img*(1-ins[...,None])+colr*ins[...,None]
    return Image.fromarray(img.clip(0,255).astype('uint8')).convert('RGBA')
stone=paint(4,8,4,(74,96,116),.13,2.5,11)
# 부술 수 있는 벽은 부술 수 없는 돌보다 뚜렷이 밝아, 색을 몰라도 갈린다. 색은 옅게 두어 주인공과 신호가 먼저 보인다.
brick=paint(4,16,8,(190,140,114),.17,2,23,jit=0)
back=paint(4,8,4,(34,56,76),.08,2,31,light=.06)
def caps(base,moss,seed,W=4*P,H=34):
    r=random.Random(seed); i=Image.new('RGBA',(W*2,H*2),(0,0,0,0)); d=ImageDraw.Draw(i)
    x=0; n=0
    ws=[r.randint(74,118) for _ in range(20)]
    k=0; tot=0; use=[]
    while tot+ws[k]<W-60: use.append(ws[k]); tot+=ws[k]; k+=1
    use.append(W-tot)
    for w in use:
        t=r.uniform(.92,1.1); c1=tuple(int(min(255,v*t)) for v in base)
        d.rounded_rectangle((x*2+2,8,(x+w)*2-3,2*H-18),10,fill=tuple(int(v*.3) for v in base)+(255,))
        d.rounded_rectangle((x*2+5,11,(x+w)*2-6,2*H-22),8,fill=c1+(255,))
        d.rounded_rectangle((x*2+9,13,(x+w)*2-10,20),4,fill=tuple(int(min(255,v*1.28)) for v in c1)+(255,))
        for _ in range(4):
            a=r.randint(x*2+12,(x+w)*2-20); b=r.randint(24,2*H-30); d.line((a,b,a+r.randint(6,22),b+r.randint(-1,2)),fill=tuple(int(v*.8) for v in c1)+(255,),width=2)
        x+=w
    if moss:
        for _ in range(46):
            a=r.randint(0,2*W); l=r.randint(8,26); w=r.randint(8,20); g=r.choice(moss)
            d.ellipse((a-w,6,a+w,16+l//3),fill=g+(255,)); d.polygon([(a-w//2,12),(a+w//2,12),(a+r.randint(-4,4),12+l)],fill=g+(255,))
    return i.resize((W,H),Image.LANCZOS)
cap_stone=caps((150,176,186),[(74,128,96),(96,150,104),(56,104,90)],3)
cap_brick=caps((226,168,122),None,5)
# 자료실의 수리한 기둥에서 떼어 낸 몸통. 하나는 맨 돌이고 하나는 쇠로 죈 자리다.
SHAFT=Image.open(Path(__file__).resolve().parents[2]/'docs/design/skyworks/original/stone.webp').convert('RGBA')
def pillar(seed, rows):
    r=random.Random(seed); S=2; i=Image.new('RGBA',(P*S,P*S),(0,0,0,0)); d=ImageDraw.Draw(i)
    stone=SHAFT.crop((418+177,rows[0],418+243,rows[1])).resize((78*S,P*S),Image.LANCZOS)
    # 홈의 그늘을 옅게 눌러 금이 먼저 보이게 한다.
    stone=stone.convert('RGB').point([int(min(255,150+(v-150)*.62)*1.13) if v>60 else v for v in range(256)]*3)
    d.rectangle((6*S,0,90*S,P*S),fill=(24,24,34,255)); i.paste(stone,(9*S,0))
    x,y=r.randint(36,60),0; pts=[(x*S,0)]
    while y<P:
        y+=r.randint(9,17); x=min(76,max(20,x+r.choice([-1,1])*r.randint(9,22))); pts.append((x*S,min(P,y)*S))
        if r.random()<.75: e=x+r.choice([-1,1])*r.randint(14,30); d.line((x*S,y*S,max(14,min(82,e))*S,(y+r.randint(3,11))*S),fill=(46,30,34,255),width=6)
    d.line(pts,fill=(46,30,34,255),width=13,joint='curve'); d.line([(a+5,b) for a,b in pts],fill=(255,250,224,255),width=2)
    return i.resize((P,P),Image.LANCZOS)
pil=Image.new('RGBA',(P*2,P)); pil.paste(pillar(4,(258,333)),(0,0)); pil.paste(pillar(9,(257,302)),(P,0))
def plank():
    S=2; W=2*P; H=40; i=Image.new('RGBA',(W*S,H*S),(0,0,0,0)); d=ImageDraw.Draw(i); r=random.Random(2)
    for k in range(2):
        x=k*P
        d.rounded_rectangle(((x+1)*S,2*S,(x+P-1)*S,22*S),6,fill=(40,26,24,255)); d.rounded_rectangle(((x+3)*S,4*S,(x+P-3)*S,20*S),5,fill=(172,122,74,255))
        d.rectangle(((x+4)*S,4*S,(x+P-4)*S,8*S),fill=(214,164,104,255))
        for _ in range(5): a=r.randint(x+8,x+60); b=r.randint(10,18); d.line((a*S,b*S,(a+r.randint(10,28))*S,b*S),fill=(126,82,52,255),width=2)
        for q in (x+10,x+P-10): d.ellipse(((q-3)*S,10*S,(q+3)*S,16*S),fill=(66,44,38,255))
    return i.resize((W,H),Image.LANCZOS)
def bell():
    S=3; W,H=150,170; i=Image.new('RGBA',(W*S,H*S),(0,0,0,0)); d=ImageDraw.Draw(i); ink=(44,28,26,255)
    def prof(g):
        L=[]
        for k in range(41):
            t=k/40; w=22+20*t**.8+22*max(0,t-.72)**1.4*5.2; L.append((W/2-w-g,34+t*96+(g if k==40 else -g if k==0 else 0)))
        return [(x*S,y*S) for x,y in L]+[((W-x)*S,y*S) for x,y in reversed(L)]
    d.ellipse(((W/2-13)*S,6*S,(W/2+13)*S,40*S),outline=ink,width=9*S); d.ellipse(((W/2-11)*S,8*S,(W/2+11)*S,38*S),outline=(214,160,62,255),width=5*S)
    d.ellipse(((W/2-12)*S,122*S,(W/2+12)*S,150*S),fill=ink); d.ellipse(((W/2-9)*S,125*S,(W/2+9)*S,147*S),fill=(150,104,44,255))
    d.polygon(prof(4),fill=ink); d.polygon(prof(0),fill=(222,166,66,255))
    msk=Image.new('L',i.size,0); ImageDraw.Draw(msk).polygon(prof(0),fill=255)
    sh=np.asarray(i).astype(float).copy(); xx=np.linspace(-1,1,W*S)[None,:,None]
    f=1.0+.42*np.exp(-((xx+.28)/.13)**2)-.42*np.clip(xx-.05,0,1)-.25*np.clip(-xx-.45,0,1)
    t=nd.gaussian_filter(np.random.default_rng(1).standard_normal(sh.shape[:2]),(3,7)); t=t/t.std()*.05
    mm=(np.asarray(msk)>0)[...,None]; sh[...,:3]=np.where(mm,sh[...,:3]*(f+t[...,None]),sh[...,:3])
    i=Image.fromarray(sh.clip(0,255).astype('uint8'),'RGBA'); d=ImageDraw.Draw(i)
    for y,w in ((58,30),(108,46)): 
        d.line(((W/2-w)*S,y*S,(W/2+w)*S,y*S),fill=(120,76,34,255),width=2*S)
    return i.resize((W,H),Image.LANCZOS)
out['bell']=(bell(),(75,12))
for n,i in dict(stone=stone,brick=brick,back=back,cap_stone=cap_stone,cap_brick=cap_brick,pillar=pil,plank=plank()).items(): out[n]=(i,(0,0))
# ---- 한 장에 담기
W=1024; items=sorted([(k,v) for k,v in out.items() if isinstance(v[0],Image.Image)],key=lambda t:-t[1][0].height)
x=y=rh=0; pos={}
for k,(i,p) in items:
    if x+i.width+4>W: x=0;y+=rh+4;rh=0
    pos[k]=(x+2,y+2); x+=i.width+4; rh=max(rh,i.height)
H=y+rh+4
at=Image.new('RGBA',(W,H),(0,0,0,0))
src=["//! tools/hook_art/atlas.py가 쓴 표. 손으로 고치지 않는다.\n","use super::draw::Part;\n"]
for k in sorted(pos):
    i,p=out[k]; at.paste(i,pos[k])
    if k in ("back", "bell", "plank"): continue  # Preserve atlas coordinates without exporting the retired backdrop, bell and plank.
    src.append(f"pub const {k.upper()}: Part = Part::new({pos[k][0]}., {pos[k][1]}., {i.width}., {i.height}., {p[0]:.1f}, {p[1]:.1f});\n")
sx,sy=out['guard_shoulder']; src.append(f"/// 문지기 발에서 어깨까지.\npub const SHOULDER: (f32, f32) = ({sx:.1f}, {sy:.1f});\n")
root=Path(__file__).resolve().parents[2]
(root/'src/hook/sheet.rs').write_text(''.join(src))
al=np.asarray(at).copy(); al[al[...,3]==0]=0; at=Image.fromarray(al)
at.quantize(256,method=Image.Quantize.FASTOCTREE,dither=Image.Dither.FLOYDSTEINBERG).save(root/'assets/hook/atlas.png',optimize=True)
