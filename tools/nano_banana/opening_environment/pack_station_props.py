from pathlib import Path
from PIL import Image
import numpy as np, json, hashlib
P=Path(__file__).resolve().parent
src=P/'station-props-original.webp'
rgb=np.array(Image.open(src).convert('RGB'),dtype=np.float32)
# Magenta-key the provider's flat chroma background. Soft antialiased
# edges are unmixed against the measured background; opaque art stays intact.
r,g,b=rgb.transpose(2,0,1);d=np.minimum(r,b)-g
a=np.clip((225-d)/170,0,1)
key=np.array([253,3,251],dtype=np.float32)
out=np.clip((rgb-(1-a[:,:,None])*key)/np.maximum(a[:,:,None],0.001),0,255)
# Suppress residual key-color spill on fine wrought-iron edges only.
# None of the approved navy/bronze/cream materials use magenta.
spill=np.maximum(0,np.minimum(out[:,:,0],out[:,:,2])-out[:,:,1]-7)
out[:,:,0]-=spill
out[:,:,2]-=spill
rgba=np.uint8(np.dstack([out,a*255])+0.5)
rgba[rgba[:,:,3]==0,:3]=0
segments=[('column',(0,0,416,434),(4,4),'bottom-center'),('arch_half',(416,0,832,434),(140,4),'bottom-left'),('balustrade',(832,0,1248,434),(608,4),'bottom-center'),('lantern',(0,434,416,832),(492,4),'top-center'),('bench',(416,434,832,832),(608,156),'bottom-center')]
atlas=Image.new('RGBA',(1024,384))
items={}
for name,(x0,y0,x1,y1),(px,py),kind in segments:
 cell=Image.fromarray(rgba[y0:y1,x0:x1]); box=cell.getchannel('A').getbbox();assert box
 x0b,y0b,x1b,y1b=box
 crop=cell.crop((max(0,x0b-2),max(0,y0b-2),min(cell.width,x1b+2),min(cell.height,y1b+2)))
 w,h=crop.size
 assert px+w<=atlas.width and py+h<=atlas.height
 assert atlas.crop((px,py,px+w,py+h)).getchannel('A').getbbox() is None
 atlas.paste(crop,(px,py))
 pivot={'bottom-center':[w//2,h-3],'top-center':[w//2,2],'bottom-left':[2,h-3]}[kind]
 items[name]={'rect':[px,py,w,h],'pivot_px':pivot,'source_cell':[x0,y0,x1,y1]}
 crop.save(P/f'prop-{name}.png')
atlas.save(P/'station-props-atlas.png',optimize=True)
meta={'format':'RGBA8 straight alpha, 1024x384, chroma keyed', 'source':src.name,'source_sha256':hashlib.sha256(src.read_bytes()).hexdigest(),'pieces':items,'excluded':'cargo object has visible provider marker overlapping its painted surface; not used. Original preserved.', 'notes':'Authored pivots. Noncolliding art only. Size to geometry and player proportions; mirroring arch_half can form a support pair. No body/geometry/UI edits.'}
(P/'station-props-atlas.json').write_text(json.dumps(meta,indent=2)+'\n')
print(json.dumps(meta,indent=2));print('output bytes', (P/'station-props-atlas.png').stat().st_size)
preview=Image.new('RGBA',atlas.size,(47,62,85,255));preview.alpha_composite(atlas);preview.convert('RGB').save(P/'station-props-atlas-preview.jpg',quality=92)
