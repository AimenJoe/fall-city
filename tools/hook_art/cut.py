"""시안에서 인물과 적을 오려 내는 도구."""
import sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from scipy import ndimage as nd
S=sys.argv[1].rstrip('/')+'/'
def cut(path, box, tol, seeds=(), drop=(), keep=None, floor=None, floor_tol=None, shrink=1):
    im=Image.open(S+path).convert('RGB').crop(box); a=np.asarray(im).astype(float)
    h,w,_=a.shape
    bg=np.median(np.concatenate([a[:6].reshape(-1,3),a[-6:].reshape(-1,3)]),0)
    sm=nd.gaussian_filter(a,(1,1,0))
    d=np.sqrt(((sm-bg)**2*np.array([1,1.2,1.4])).sum(2))
    near=d<tol
    if floor: # shadow strokes under the feet
        y0=floor; lum=sm.mean(2); near[y0:]|=(d[y0:]<floor_tol)
    m=Image.fromarray((near*255).astype('uint8')); 
    dr=ImageDraw.Draw(m)
    for p in drop: dr.polygon(p,fill=255)
    near=np.asarray(m)>0
    lab,n=nd.label(near)
    ok=set(np.unique(np.concatenate([lab[0],lab[-1],lab[:,0],lab[:,-1]])))
    for x,y in seeds: ok.add(lab[y,x])
    ok.discard(0)
    back=np.isin(lab,list(ok))
    fg=~back
    lab,n=nd.label(fg)
    if n>1:
        sz=nd.sum(fg,lab,range(1,n+1)); fg=lab==(1+int(np.argmax(sz)))
    if keep:
        k=Image.new('L',(w,h),0); ImageDraw.Draw(k).polygon(keep,fill=255); fg&=np.asarray(k)>0
    if shrink: fg=nd.binary_erosion(fg,iterations=shrink)
    al=nd.gaussian_filter(fg.astype(float),0.8); al=np.clip((al-0.15)/0.7,0,1)
    # pull edge colours inward so that the paper never shows as a rim
    inner=nd.binary_erosion(fg,iterations=2); idx=nd.distance_transform_edt(~inner,return_distances=False,return_indices=True)
    col=a[idx[0],idx[1]]; out=np.where(inner[...,None],a,col)
    r=Image.fromarray(np.dstack([out,al*255]).clip(0,255).astype('uint8'),'RGBA')
    return r
