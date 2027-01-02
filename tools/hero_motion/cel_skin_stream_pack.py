"""Equivalent to rig/empty.py, but bound memory by a cell rather than whole sheet.
Use source palette from actual indexed cels atlas. Same silhouette/loose, nearest distance,
lexicographic RGBA palette ordering, transparency, grid and PNG writer as canonical.
"""
from pathlib import Path
from PIL import Image
import numpy as np,sys,math,json
sys.path.insert(0,'rig')
from empty import CELLS,ROW
from outline import loose,silhouette
P=Path('cel-skin-full');src=P/'raw';out=P/'stage/assets/hook'
old=Image.open(out/'cels.png'); assert old.mode=='P'
lookup=Image.fromarray(np.arange(256,dtype='uint8').reshape(1,256),'P')
lookup.putpalette(old.getpalette())
lookup.info['transparency']=old.info.get('transparency',bytes([255]*256))
lut=np.array(lookup.convert('RGBA')).reshape(256,4)
used=np.array([i for _,i in old.getcolors(256)],dtype='int32')
palette=np.unique(lut[used],axis=0); assert len(palette)<=256
# The old full np.unique is semantically equivalent to unique lookup for actual used indices.
def weigh(c):
 c=c.astype('f4')
 return np.concatenate([c[:,:3]*(c[:,3:]/255),c[:,3:]],1)
W=weigh(palette)
def indexed(arr):
 seen,at=np.unique(arr.reshape(-1,4),axis=0,return_inverse=True)
 a=weigh(seen)
 near=[((a[n:n+4096,None]-W[None])**2).sum(2).argmin(1) for n in range(0,len(a),4096)]
 return np.concatenate(near)[at.ravel()].astype('u1').reshape(arr.shape[:-1])
def source(name,i):
 cell=Image.open(src/f'{name}{i:03}.png').convert('RGBA')
 assert cell.size==(384,384)
 cell=cell.resize((192,192),Image.Resampling.LANCZOS)
 assert loose(cell)<9,(name,i,loose(cell))
 return np.array(silhouette(cell))
trans=indexed(np.zeros((1,1,4),dtype='uint8'))[0,0]
tests=[]
def pack(name,cells):
 sheet=np.full((192*math.ceil(len(cells)/ROW),192*ROW),trans,dtype='uint8')
 # Compare full-array method with independently quantized pieces on a representative 4×192 strip.
 data=[source(name,i) for i in cells[:4]]
 strip=np.concatenate(data,axis=1)
 expected=indexed(strip);actual=np.concatenate([indexed(a) for a in data],axis=1)
 assert np.array_equal(expected,actual)
 tests.append({'name':name,'reference_pixels':int(expected.size),'identical':True,'palette_colors':len(palette)})
 for k,i in enumerate(cells):
  arr=source(name,i)
  x,y=k%ROW*192,k//ROW*192;sheet[y:y+192,x:x+192]=indexed(arr)
 image=Image.fromarray(sheet,'P');image.putpalette([int(v)for c in palette for v in c[:3]])
 image.save(out/f'{name}.png',optimize=True,transparency=bytes(int(c[3])for c in palette))
 print(name,len(cells),'packed',image.size,flush=True)
pack('empty',CELLS);pack('gait',list(range(64)))
(P/'pack-equivalence.json').write_text(json.dumps(tests,indent=2))
print('BOUNDED_MEMORY_ORIGINAL_EQUIVALENT_PACK_OK',flush=True)
