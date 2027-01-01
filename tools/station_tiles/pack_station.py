"""Draft Central Station visual atlas from 1536x1024 original material sheet.
Collision map and region selector remain in Fall City; this packs only textures.
Re-run from this folder. Exact sample bounds follow station-source.png.
"""
from pathlib import Path
import hashlib,json, numpy as np
from PIL import Image
p=Path(__file__).parent
s=Image.open(p/'station-source.png').convert('RGB')
assert s.size==(1536,1024)
def periodic(img,w=12,axes=(0,1)):
    a=np.array(img.convert('RGBA')).astype(np.float32)
    original=a.copy()
    for axis in axes:
        n=a.shape[axis]
        # Opposing boundary rows/cols have a common mean, smoothly return to original.
        for k in range(w):
            g=(1-k/w)**2
            if axis==1:
                l=a[:,k,:].copy();r=a[:,n-1-k,:].copy()
                m=(l+r)/2
                a[:,k,:]=l*(1-g)+m*g
                a[:,n-1-k,:]=r*(1-g)+m*g
            else:
                l=a[k,:,:].copy();r=a[n-1-k,:,:].copy()
                m=(l+r)/2
                a[k,:,:]=l*(1-g)+m*g
                a[n-1-k,:,:]=r*(1-g)+m*g
    v=np.clip(np.rint(a),0,255).astype(np.uint8)
    def mae(x,axis):
        return float(np.mean(np.abs((x[:,0,:3] if axis==1 else x[0,:,:3]).astype(float)-(x[:,-1,:3] if axis==1 else x[-1,:,:3]).astype(float))))
    checks={str(axis):{'before':round(mae(original,axis),2),'after':round(mae(v,axis),2)} for axis in axes}
    for axis in axes:assert checks[str(axis)]['after']<=0.05,checks
    return Image.fromarray(v,'RGBA'),checks
def material(x):
    return periodic(s.crop((x+1,1,x+511,511)).resize((384,384),Image.Resampling.LANCZOS))
stone,sc=material(0);back,bc=material(512);brick,rc=material(1024)
cap,cc=periodic(s.crop((0,584,512,653)).resize((384,34),Image.Resampling.LANCZOS),w=10,axes=(1,))
capbr,cbc=periodic(s.crop((1025,0,1535,80)).resize((384,34),Image.Resampling.LANCZOS),w=10,axes=(1,))
# Extract thin bridge strip and remove only near-background colors.
patch=s.crop((512,722,1024,796)).convert('RGBA')
a=np.array(patch).astype(np.int16)
bg=np.median(np.array(s.crop((540,530,1000,700)),dtype=float),axis=(0,1))
dist=np.max(np.abs(a[:,:,:3]-bg),axis=-1)
alpha=np.clip((dist-8)/20,0,1)
a[:,:,3]=(alpha*255).astype(np.int16)
a[a[:,:,3]==0,:3]=0
cut=Image.fromarray(a.astype(np.uint8),'RGBA')
# top render edge is y=0; 40 px image with empty underside
plank=Image.new('RGBA',(192,40))
im=cut.resize((192,28),Image.Resampling.LANCZOS)
plank.alpha_composite(im,(0,0))
plank,pc=periodic(plank,w=5,axes=(1,))
# Fractured column variants: same actual crack, preserved / mirrored. Crop excludes navy background.
frag=s.crop((1329,694,1460,825)).resize((96,96),Image.Resampling.LANCZOS).convert('RGBA')
pillar=Image.new('RGBA',(192,96));pillar.paste(frag,(0,0));pillar.paste(frag.transpose(Image.Transpose.FLIP_LEFT_RIGHT),(96,0))
# module in a new dedicated atlas; extruded 2 px gutters for linear filtering.
parts={'STONE':stone,'BRICK':brick,'BACK':back,'CAP_STONE':cap,'CAP_BRICK':capbr,'PILLAR':pillar,'PLANK':plank}
coords={'STONE':(4,4),'BRICK':(396,4),'BACK':(4,396),'CAP_STONE':(396,396),'CAP_BRICK':(396,438),'PILLAR':(396,480),'PLANK':(396,584)}
atlas=Image.new('RGBA',(1024,800))
for key,im in parts.items():
    x,y=coords[key];w,h=im.size
    a=np.array(im)
    pad=Image.fromarray(np.pad(a,((2,2),(2,2),(0,0)),mode='edge'),'RGBA')
    atlas.paste(pad,(x-2,y-2))
    assert (x+w+2)<=atlas.width and (y+h+2)<=atlas.height
    # source data exact, neighboring filtering gutter exact
    assert np.array_equal(np.array(atlas.crop((x,y,x+w,y+h))),a)
    assert np.array_equal(np.array(atlas.crop((x-1,y,x,y+h)))[:,0],a[:,0])
atlas.save(p.parents[1]/'assets/painted/station-masonry.png',optimize=True)
metadata={'source':'station-source.png','source_sha256':hashlib.sha256((p/'station-source.png').read_bytes()).hexdigest(),'status':'central station trial','world_cell':40,'tex_cell':96,'size':[atlas.width,atlas.height],'extrusion_px':2,'parts':{k:{'rect':[*coords[k],*v.size],'pivot':[0,0]} for k,v in parts.items()},'seam_rgb_mae':{'STONE':sc,'BRICK':rc,'BACK':bc,'CAP_STONE':cc,'CAP_BRICK':cbc,'PLANK':pc},'notes':['No changes to Tile physics or collision.','BACK is decorative noncolliding region-specific material.','STONE/BRICK sampled 4x4 cyclic in existing cell code; plank and pillar 2 variants.','Cap/plank horizontally continuous; PILLAR crack is not tileable vertical decoration.','Color contrast and real platform rendering need browser and iPhone checks.']}
(p/'station-atlas-preview.json').write_text(json.dumps(metadata,ensure_ascii=False,indent=2)+'\n')

lines = ["// tools/station_tiles/pack_station.py", "const STATION: Kit = Kit {"]
for key, item in metadata["parts"].items():
    x,y,w,h = item["rect"]
    assert np.array_equal(np.array(atlas)[y-2:y+h+2,x-2:x+w+2],np.pad(np.array(parts[key]),((2,2),(2,2),(0,0)),mode="edge"))
    if key != "BACK":
        lines.append(f"    {key.lower()}: Part::new({x}., {y}., {w}., {h}., 0., 0.),")
lines.append("};")
(p.parents[1]/"src/hook/draw/station_kit.rs").write_text("\n".join(lines)+"\n")
