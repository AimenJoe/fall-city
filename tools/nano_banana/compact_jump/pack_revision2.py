from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import numpy as np,json
from hashlib import sha256
from v1_support import masked,bounds,crops,render_movie,hashfile,POSE_RANGES
ROOT=Path(__file__).parent
# Isotropic normalization using actual helmet width: 147,140,160,139 source px.
# Anchor on manually annotated utility-belt center; don't freeze head/arms or foot pose.
REVISED=[('J01-launch',.102,(674,335),(96,111)),('J02-rise',.107,(677,334),(96,110)),('J03-apex',.095,(650,363),(96,110)),('J04-descent',.107,(652,326),(96,110))]
BASE=[a[0] for a in REVISED]+['J05','J06','J07']
IDS=[0,1,1,2,2,3,3,4,4,4,5,6]

def save_art(name,scale,anchor,target):
 p=ROOT/f'{name}-original.webp';im=Image.open(p);assert im.size==(1344,756)
 masked_img=masked(im);small=masked_img.resize((round(im.width*scale),round(im.height*scale)),Image.Resampling.LANCZOS)
 dx=round(target[0]-scale*anchor[0]);dy=round(target[1]-scale*anchor[1]);cell=Image.new('RGBA',(192,192));cell.alpha_composite(small,(dx,dy))
 q=np.asarray(cell).copy();q[q[:,:,3]<7]=0;cell=Image.fromarray(q,'RGBA');cell.save(ROOT/f'{name}-cell.png')
 return cell,{'name':name,'source':p.name,'source_sha256':hashfile(p),'guide':f'{name}-guide.png','guide_sha256':hashfile(ROOT/f'{name}-guide.png'),'scale':scale,'anchor':anchor,'target':target,'offset':[dx,dy],'bounds':bounds(cell),'rgba_sha256':sha256(cell.tobytes()).hexdigest()}

def main():
 cells=[];meta=[]
 for params in REVISED:
  c,m=save_art(*params);cells.append(c);meta.append(m)
 for name in ['J05','J06','J07']:
  c=Image.open(ROOT/f'{name}-cell.png').convert('RGBA');p=ROOT/f'{name}-unarmed-original.webp';cells.append(c);meta.append({'name':name,'source':p.name,'source_sha256':hashfile(p),'preserved_v1':True,'bounds':bounds(c),'rgba_sha256':sha256(c.tobytes()).hexdigest()})
 assert bounds(cells[-2])[-1]==150 and bounds(cells[-1])[-1]==150
 # Existing layout/poses retained, each new source deliberately held according to phase bins.
 atlas=Image.new('RGBA',(768,576));v2=[]
 for i,src in enumerate(IDS):
  cell=cells[src];v2.append(cell);atlas.alpha_composite(cell,(i%4*192,i//4*192))
 atlas.save(ROOT/'revision2-jump.png')
 manifest={'cell':[192,192],'pivot':[96,151],'source_unique_count':7,'new_guided_frames':4,'source_frames':meta,'mapping':[{'range':r,'source':BASE[i]} for r,i in zip(POSE_RANGES,IDS)],'atlas_sha256':hashfile(ROOT/'revision2-jump.png'),'status':'candidate, no runtime changes'}
 (ROOT/'revision2-frames.json').write_text(json.dumps(manifest,indent=2)+'\n')
 old=crops(Image.open(ROOT/'baseline-forward.png').convert('RGBA'));old[10:]=crops(Image.open(ROOT/'baseline-standing.png').convert('RGBA'))[10:]
 v1=crops(Image.open(ROOT/'v1-candidate-jump.png').convert('RGBA'));idle=Image.open(ROOT/'baseline-idle.png').convert('RGBA')
 # Three rows, common full-cell crop and scale for visual comparison; no per-frame resizing.
 proof=Image.new('RGB',(12*183,3*290),'#8aa3ae');d=ImageDraw.Draw(proof);f=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',16)
 for row,arr in enumerate([old,v1,v2]):
  for i,cell in enumerate(arr):
   crop=cell.crop((58,70,134,158)).resize((171,198),Image.Resampling.NEAREST);at=(i*183,row*290+42);proof.paste(crop,at,crop)
   d.text((i*183+5,row*290+7),f'{i} / '+(['current','v1',BASE[IDS[i]]][row]),font=f,fill='#152430')
   d.line((i*183,row*290+224,i*183+180,row*290+224),fill='#e4c78a',width=2)
 proof.save(ROOT/'Jump-revision2-proof.png')
 for wh in [(844,390),(568,320)]:render_movie(*wh,v1,v2,idle)
 print(json.dumps(manifest,indent=2))
if __name__=='__main__':main()
