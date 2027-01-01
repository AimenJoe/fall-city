from pathlib import Path
import os,sys
from PIL import Image,ImageChops
import numpy as np
root=Path(os.environ['RIG'])
sys.path.insert(0,str(root))
from outline import silhouette
out=Path(os.environ['CEL_OUT'])
atlas=Image.open(root.parents[2]/'assets/hook/palm.png').convert('RGBA')
assert atlas.size==(1728,576)
def cell(A,i):
    x=i%6*288;y=i//6*192
    return A.crop((x,y,x+288,y+192))
def render(K,i):
    f=Image.open(out/K/f'palm{i:03}.png').convert('RGBA')
    assert abs(f.getbbox()[3]-302)<=4
    return silhouette(f.resize((288,192),Image.Resampling.LANCZOS))
def patch(base,v,i):
    base.paste(v,(i%6*288,i//6*192))
for k in 'ABC':
    a=atlas.copy()
    for i in [1,2,3,4,6,7]:
        im=render('A' if k=='B'and i!=3 else k,i)
        if k=='A':
            orig=cell(atlas,i)
            print('A',i,'alpha MAE / cell',round(float(np.abs(np.array(orig.getchannel('A'),float)-np.array(im.getchannel('A'),float)).mean()),3))
        patch(a,im,i)
    a.save(out/(k+'.png'))
    (out/(k+'.rgba')).write_bytes(a.tobytes())
(out/'release.rgba').write_bytes(atlas.tobytes())
