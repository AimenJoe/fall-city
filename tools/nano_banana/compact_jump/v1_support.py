"""Fall City frame-by-frame artist comparison. No motion reconstruction or drawn fallback.
Accept only original Gemini output files; deterministic alpha and uniform downsample.
"""
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import numpy as np
from scipy import ndimage
from hashlib import sha256
import json, subprocess
ROOT=Path(__file__).parent
S=.104
PIVOT=(96,151)
# Coordinates are pixel annotations on ORIGINAL 1344x756 canvases. First five
# have a common stable torso/helmet/belt so we do not independently rescale.
ANCHOR=(650,345)
TARGET=(96,111)
BASE=['J01','J02','J03','J04','J05','J06','J07']
POSE_IDS=[0,1,1,2,2,3,3,4,4,4,5,6]
POSE_RANGES=[(67,68),(69,71),(72,74),(75,76),(77,79),(80,81),(82,83),(84,84),(85,86),(87,89),(90,92),(93,95)]
def hashfile(f):return sha256(Path(f).read_bytes()).hexdigest()
def masked(src):
 rgb=np.array(src.convert('RGB')).astype(np.float32)
 bg=np.median(rgb[:40,:40],axis=(0,1))
 # Separate neutral paper from the painted outline. Keep the largest contiguous
 # silhouette, not distant source decorations; retain enclosed helmet highlights.
 signal=(rgb[:,:,1]<198) | ((rgb[:,:,0]-rgb[:,:,2])>45)
 labels,n=ndimage.label(signal,np.ones((3,3),bool));sizes=np.bincount(labels.ravel());sizes[0]=0
 main=labels==sizes.argmax();filled=ndimage.binary_fill_holes(main); holes=filled & ~main
 yy,xx=np.where(main);top=yy.min()
 # The helmet dome is bright ivory, thus holes enclosed by its ink are retained.
 head=np.arange(rgb.shape[0])[:,None] < top + 155
 main|=holes & head
 # Only high-contrast near-boundary pixels are retained, with partial alpha
 # from the antialiased edge. Interior RGB and alpha are untouched.
 near=ndimage.binary_dilation(main,iterations=2)&~main
 distance=np.max(np.abs(rgb-bg),axis=2)
 alpha=np.zeros(main.shape,dtype=np.float32);alpha[main]=1
 alpha[near]=np.clip((distance[near]-12)/125,0,.8)
 # Remove residual paper color on partial-alpha boundary against the original BG.
 rgb2=rgb.copy(); edge=(alpha>0)&(alpha<1)
 rgb2[edge]=np.clip((rgb[edge]-(1-alpha[edge,None])*bg)/alpha[edge,None],0,255)
 out=np.dstack((rgb2,np.round(alpha*255))).astype(np.uint8)
 return Image.fromarray(out,'RGBA')
def bounds(im,level=128):
 a=np.asarray(im)[:,:,3]>=level;y,x=np.where(a)
 return [int(x.min()),int(y.min()),int(x.max()),int(y.max())]
def pack(i,name):
 path=ROOT/f'{name}-unarmed-original.webp'
 im=Image.open(path);assert im.size==(1344,756)
 m=masked(im);sm=m.resize((round(im.width*S),round(im.height*S)),Image.Resampling.LANCZOS)
 dx=round(TARGET[0]-ANCHOR[0]*S);dy=round(TARGET[1]-ANCHOR[1]*S)
 if i>=5:dy=150-bounds(sm)[3]
 cell=Image.new('RGBA',(192,192));cell.alpha_composite(sm,(dx,dy))
 # Fully transparent RGB irrelevant; normalize to zero for deterministic atlas.
 q=np.array(cell);q[q[:,:,3]<7]=0;cell=Image.fromarray(q,'RGBA')
 return cell, {'source':path.name,'source_sha256':hashfile(path),'scale':S,'offset':[dx,dy],'bounds':bounds(cell),'rgba_sha256':sha256(cell.tobytes()).hexdigest()}
def crops(im):return [im.crop((i%4*192,i//4*192,(i%4+1)*192,(i//4+1)*192)) for i in range(12)]
def pose(v):return round(max(67,min(89,78+11*v/(12.8 if v<0 else 17))))
def trace(release):
 seq=[];y=0;v=-13.2
 while len(seq)<90:
  held=len(seq)<release
  if not held:v=max(-13.2*.62,v)
  v=min(18,v+(.38 if held and abs(v)<1.25 else .62 if v<0 else .84));y+=v
  if y>=0:break
  seq.append((y,pose(v)))
 return seq+[(0,p) for p in [90,91,92,93,94,94,95,95]]
def idx(p):return next(i for i,(a,b) in enumerate(POSE_RANGES) if a<=p<=b)
def render_movie(w,h,old,new,idle):
 f=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',15)
 fsmall=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',12)
 ground=h-60;drawscale=1.1*h/540;ps=round(192*drawscale)
 seq=[]
 for release,moving in [(999,False),(1,False),(999,True),(1,True)]:
  phase=trace(release);air_steps=sum(p<90 for _,p in phase); dx=4.5*h/540 if moving else 0; dist=air_steps*dx
  seq.extend([(0,None,False,release,moving,-dist/2)]*20)
  seq.extend([(y,p,True,release,moving,-dist/2+min(i+1,air_steps)*dx) for i,(y,p) in enumerate(phase)]);seq.extend([(0,None,False,release,moving,dist/2)]*25)
 # Silent 60fps, representative physics trace; not an actual WASM capture.
 args=['ffmpeg','-y','-loglevel','error','-f','rawvideo','-pix_fmt','rgb24','-s',f'{w}x{h}','-r','60','-i','-','-an','-c:v','libx264','-crf','12','-pix_fmt','yuv420p','-movflags','+faststart',str(ROOT/f'Jump-revision2-compare-{w}.mp4')]
 proc=subprocess.Popen(args,stdin=subprocess.PIPE)
 prog=0
 for y,p,air,release,moving,x_shift in seq:
  frame=Image.new('RGB',(w,h),'#b4c5c7');d=ImageDraw.Draw(frame)
  d.rectangle((0,0,w,38), fill='#152430');d.text((12,9),'COMPACT JUMP / '+('SHORT TAP' if release==1 else 'FULL HOLD')+(' / MOVING' if moving else ' / STATIONARY'),font=f,fill='#f7efdd')
  d.line((w//2,39,w//2,h),fill='#677c83',width=1);d.rectangle((0,ground,w,h),fill='#283e4a');d.line((0,ground,w,ground),fill='#d9be8d',width=2)
  if air:prog+=1
  else:prog=0
  for i,imlist in enumerate([old,new]):
   cell=idle if p is None else imlist[idx(p)]
   x=round(w*(.25+.5*i)+x_shift)
   xx=round(x-PIVOT[0]*drawscale);yy=round(ground+y*h/540-PIVOT[1]*drawscale)
   sm=cell.resize((ps,ps),Image.Resampling.LANCZOS);frame.paste(sm,(xx,yy),sm)
   name=['V1 DRAFT','V2 ANATOMY'][i];d.text((round(w*(.25+.5*i))-45,h-37),name,fill='#f7efdd',font=fsmall)
   if p is not None:d.text((round(w*(.25+.5*i))-30,h-17),f'pose {p}',fill='#afcacf',font=fsmall)
  proc.stdin.write(frame.tobytes())
 proc.stdin.close();assert proc.wait()==0

def main():
 cells=[];manifest=[]
 for i,name in enumerate(BASE):
  cell,meta=pack(i,name);cells.append(cell);manifest.append(meta);cell.save(ROOT/f'{name}-cell.png')
 atlas=Image.new('RGBA',(768,576));candidate=[]
 for i,src in enumerate(POSE_IDS):
  cell=cells[src];candidate.append(cell);atlas.alpha_composite(cell,(i%4*192,i//4*192))
 atlas.save(ROOT/'candidate-jump.png')
 meta={'cell':[192,192],'pivot':PIVOT,'source_unique_count':len(cells),'source_frames':manifest,'mapping':[{'range':r,'source':BASE[i]} for r,i in zip(POSE_RANGES,POSE_IDS)],'atlas_sha256':hashfile(ROOT/'candidate-jump.png'),'status':'artist candidate; not deployed'}
 (ROOT/'candidate-frames.json').write_text(json.dumps(meta,indent=2)+'\n')
 old=crops(Image.open(ROOT/'baseline-forward.png').convert('RGBA'));land=crops(Image.open(ROOT/'baseline-standing.png').convert('RGBA'));old[10:]=land[10:];idle=Image.open(ROOT/'baseline-idle.png').convert('RGBA')
 # Full-sized sheet proof (same scale for every crop, no per-frame auto-fitting).
 proof=Image.new('RGB',(12*144,2*300),'#8aa3ae');d=ImageDraw.Draw(proof);font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',16)
 for row,arr in enumerate([old,candidate]):
  for i,cell in enumerate(arr):
   crop=cell.crop((68,75,124,155)).resize((140,200),Image.Resampling.NEAREST)
   at=(i*144,row*300+35);proof.paste(crop,at,crop);d.text((i*144+7,row*300+8),str(i)+' / '+('old' if row==0 else BASE[POSE_IDS[i]]),font=font,fill='black')
   d.line((i*144,row*300+225,i*144+142,row*300+225),fill='#e4c78a',width=2)
 proof.save(ROOT/'Jump-artist-proof.png')
 for wh in [(844,390),(568,320)]:render_movie(*wh,old,candidate,idle)
 print(json.dumps(meta,indent=2))
if __name__=='__main__':main()
