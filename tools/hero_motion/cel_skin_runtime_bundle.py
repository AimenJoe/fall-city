"""Runtime-compatible atlas slots and complete evidence; does not edit any game source."""
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import json,numpy as np,re,hashlib,subprocess,math,sys,shutil
sys.path.insert(0,'rig')
from empty import CELLS as EMPTY,ROW
from outline import loose
P=Path('cel-skin-full');raw=P/'raw';stage=P/'stage';out=stage/'assets/hook';runtime=P/'runtime';runtime.mkdir(exist_ok=True)
mapping={}
for m in re.finditer(r'pub\(super\) const ([A-Z_]+): [^=]+ = ([\s\S]*?);',(stage/'src/hook/cel_map.rs').read_text()):
 mapping[m[1]]=json.loads(m[2])
assert mapping['EMPTY']==EMPTY and mapping['EMPTY_ROW']==ROW
empty=Image.open(out/'empty.png');idx=np.array(empty);palette=empty.getpalette();alpha=empty.info['transparency']
def take(a,i,cols=ROW,w=192,h=192):
 return a[(i//cols)*h:(i//cols+1)*h,(i%cols)*w:(i%cols+1)*w].copy()
def place(dst,i,a,cols=ROW):
 y,x=i//cols*192,i%cols*192;dst[y:y+192,x:x+192]=a
def save_p(a,p):
 im=Image.fromarray(a.astype('uint8'),'P');im.putpalette(palette);im.save(p,optimize=True,transparency=alpha)
J=[187,25,188,26,189,27,190,28,191,29,30,31]
JUMP_FIRST=49;BARE_IDLE=len(EMPTY);B=[0,5,119,125,130,136]
chart=idx.copy()
assert EMPTY[JUMP_FIRST:JUMP_FIRST+12]==list(range(117,129))
Jframes=[take(idx,EMPTY.index(i)) for i in J]
Bframes=[take(idx,EMPTY.index(i)) for i in B]
for i,a in enumerate(Jframes):place(chart,JUMP_FIRST+i,a)
for i,a in enumerate([take(idx,EMPTY.index(0))]+Bframes):place(chart,BARE_IDLE+i,a)
save_p(chart,runtime/'empty-runtime.png')
save_p(np.concatenate([np.concatenate(Jframes[i:i+4],axis=1) for i in range(0,12,4)],axis=0),runtime/'jump-12.png')
save_p(np.concatenate(Bframes,axis=1),runtime/'breathing.png')
save_p(take(idx,EMPTY.index(0)),runtime/'idle.png')
shutil.copyfile(out/'gait.png',runtime/'gait-runtime.png')
for i in range(len(EMPTY)):
 if not JUMP_FIRST<=i<JUMP_FIRST+12:assert np.array_equal(take(chart,i),take(idx,i))
for i,j in enumerate(J):assert np.array_equal(take(chart,JUMP_FIRST+i),take(idx,EMPTY.index(j)))
for i,j in enumerate([0]+B):assert np.array_equal(take(chart,BARE_IDLE+i),take(idx,EMPTY.index(j)))
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def sha_git(p):
 data=Path(p).read_bytes();return hashlib.sha1(f'blob {len(data)}\0'.encode()+data).hexdigest()
families=[('moves','cels',list(range(len(mapping['GRIP']))),192,192,20),('arc','arc',list(range(102)),288,224,12),('palm','palm',list(range(17)),288,192,6),('followups','followups',list(range(41)),288,224,6),('empty','empty',EMPTY,192,192,ROW),('gait','gait',list(range(64)),192,192,ROW)]
frames=[];atlas=[]
for kind,name,indices,w,h,cols in families:
 png=out/f'{name}.png';a=Image.open(png)
 assert a.size==(cols*w,math.ceil(len(indices)/cols)*h)
 assert max(a.size)<=4096
 for k,i in enumerate(indices):
  p=raw/f'{kind}{i:03}.png';im=Image.open(p).convert('RGBA')
  assert im.size==(w*2,h*2)
  b=im.getbbox();base=77 if kind=='arc' and (24<=i<36 or i>=46) else 41;py=h-base
  q=a.crop((k%cols*w,k//cols*h,(k%cols+1)*w,(k//cols+1)*h)).convert('RGBA')
  packed_bbox=q.getchannel('A').point(lambda v:255 if v>=128 else 0).getbbox()
  assert packed_bbox
  record={'family':kind,'source_id':i,'atlas_cell':k,'raw_sha256':sha(p),'rgba_sha256':hashlib.sha256(q.tobytes()).hexdigest(),'raw_bbox':b,'packed_bbox_alpha128':packed_bbox,'pivot':[w//2,py],'source_ppm':42 if w==192 else 56,
   'asset_rect':[k%cols*w,k//cols*h,w,h]}
  ground=False
  if kind in ('moves','empty') and (i in [*range(8),30,31,*range(117,141)]):ground=True
  if kind=='gait':
   # Run planted phase 0..4 or 8..12; walk always has support, per original moves.py.
   ground=i%32<16 or i%16 in (*range(5),*range(8,13))
  if kind=='palm' or (kind=='followups' and not 18<=i<=22):
   ground=True
  if kind=='moves' and (100<=i<117 or 220<=i<227):ground=True
  if ground:
   record['contact_delta_raw_ppm_pixels']=b[3]-2*py
  frames.append(record)
 atlas.append({'family':kind,'file':f'{name}.png','columns':cols,'count':len(indices),'cell':[w,h],'texture_size':a.size,'sha256':sha(png),'bytes':png.stat().st_size})
assert len(frames)==len(list(raw.glob('*.png')))==sum(len(row[2]) for row in families)
contacts=[r for r in frames if 'contact_delta_raw_ppm_pixels'in r]
contact_warn=[r for r in contacts if abs(r['contact_delta_raw_ppm_pixels'])>4]
base=P/'baseline-anchors';compare={}
for n in ('cloth','gait','sweep','tips'):
 old=json.loads((base/(n+'.json')).read_text());new=json.loads((raw/(n+'.json')).read_text())
 if isinstance(old,dict):
  compare[n]={k:{'count':len(old[k]),'identical':old[k]==new[k]}for k in old}
 else:compare[n]={'count':len(old),'identical':old==new}
AIR=[0,0,1,1,1,2,2,2,3,3,4,4,4,5,5,6,6,7,8,8,9,9,9,10,10,10,11,11,11]
M={'status':'full canonical local bake/pack candidate; no runtime integration or device QA','source':'AimenJoe/fall-city release/v0.3 tools/hero_motion/rig; see source_git_blobs',
   'source_git_blobs':{p.name:sha_git(p) for p in Path('rig').glob('*.py')},
   'current_release_cel_map_git_blob':'d00a03341cb49929368733d131377d84b8e9796c',
   'current_release_map_equality':{'unchanged':['CELLS','ARCS','TICKS','GRASP','TIPS','HURL','COLS','CUTNECK','COMBONECK','CUTGRIP','COMBOGRIP','GAIT_NECK','GAIT_GRIP','GAIT_VEIL','GLOVE','EMPTY','EMPTY_ROW','SWEEP'],'retreat_and_helmet':['NECK','GRIP','BROW','VEIL'],'changed_only_helmet':['CUTBROW','COMBOBROW','CUTVEIL','COMBOVEIL','GAIT_BROW']},
   'anchor_compare':compare,'atlas':atlas,'all_frames':frames,'ground_audit':{'sample_count':len(contacts),'max_abs_raw_source_px':max(abs(r['contact_delta_raw_ppm_pixels'])for r in contacts),'warnings_abs_gt4_raw_px':[{'family':r['family'],'source_id':r['source_id'],'raw_delta':r['contact_delta_raw_ppm_pixels']}for r in contact_warn],'note':'Canonical pack.py boundary, loose, attack/rope/floor assertions passed. These additional sample warnings are not failure of original pack; source-pixel delta is doubled game pixel resolution. Two original towing hop phases have wider tolerances.'},
   'runtime':{'sheet_camera':'270deg original; movement 42px/m, wide attack/arc 56px/m; preserve original Frame::of scale (wide *.76, movement pose.size*1.2*stretch), remove legacy preweapon-only Nano multiplier 1.1',
              'weapon':'Existing sword geometry/skin overlay unchanged. Spear/Hammer runtime Imprint::butt/equipment share original hand/tip; no distinct body atlas in canonical rig and no new weapon motion authored.',
              'gait':{'file':'runtime/gait-runtime.png','walk_armed':list(range(16)),'run_armed':list(range(16,32)),'walk_bare':list(range(32,48)),'run_bare':list(range(48,64)),'cycle_world_units':[66,132],'phase':'original 32 distance bins reduced to 16 source cells; preserve runtime selection'},
              'canonical_empty':'stage/assets/hook/empty.png retains 101 exact EMPTY order cells; 32 original neutral idle render indices 0..7 and 117..140; non-EMPTY source IDs deliberately absent in original (pre-weapon inaccessible; no new fallback behavior)',
              'empty_absent_source_ids':sorted(set(range(len(mapping['GRIP'])))-set(EMPTY)),
              'runtime_empty':{'file':'runtime/empty-runtime.png','same_dimensions_as_original':True,'BARE_IDLE':BARE_IDLE,'breathing_slots':[BARE_IDLE+1+i for i in range(6)],'breathing_sources':B,'idle_source':0,
                  'JUMP_FIRST':JUMP_FIRST,'jump_entries':[{'runtime_slot':JUMP_FIRST+i,'source_move_cell':j,'canonical_empty_slot':EMPTY.index(j)} for i,j in enumerate(J)],'raw_source_names':[f'empty{j:03}.png'for j in J],
                  'static_AIR_by_pose_67_to_95':AIR,'armed_CELLS_by_pose_67_to_95':mapping['CELLS'][67:96],
                  'flight_priority':'Preserve original Flight::slot age/remaining and special 197/198 turning semantics (J01..J10 selected by phase; C30/C31 actual contact); no early fallback to falling pose. Slots 49..60 replace existing 117..128 neutral-idle positions only in runtime copy; raw and canonical empty sheet preserve all 32 idle originals.',
                  'runtime_bare_idle_anchors':'raw/neutral-idle-anchors.json (source IDs 32); keep bare own visor or apply consistent recalibrated helmet overlay on both gear states; no fixed armed idle anchors on neutral body.'},
              'scarf':'Original neck anchors/sweep/grip exact. Collar optional in baked body; tails remain existing runtime layers. Equipment ownership must not hide a stowed weapon incorrectly. Use new BROW/VEIL if runtime overlay used; do not reapply original gold/red highlights to armed only.'},
   'runtime_files':{p.name:{'sha256':sha(p),'bytes':p.stat().st_size,'size':Image.open(p).size}for p in runtime.glob('*.png')},
   'pack_method':'Original pack.py completed for cels/arc/palm/followups. Memory-bounded exact empty/gait palette/outline/index formula; 147456 pixels per family reference full-array comparison exact; all per-cell original loose assertions.',
   'omissions':['Runtime scarf animation and alternate weapon overlays remain runtime code, not new baked pose families','No game integration or actual device capture performed; runtime slot/scale and ownership change required','Original airborne/ground action dynamics retained, not rewritten; actual controls and short-tap ascent require technical QA.']}
(P/'manifest.json').write_text(json.dumps(M,indent=2))
print('FRAME COUNT',len(frames),'ground max',M['ground_audit']['max_abs_raw_source_px'],'warnings',M['ground_audit']['warnings_abs_gt4_raw_px'])
# Normal-speed proof using full packed canonical cells and phase selection.
assets={n:Image.open(out/f'{n}.png').convert('RGBA')for n in ('cels','gait','palm','followups','arc')}
assets['empty-runtime']=Image.open(runtime/'empty-runtime.png').convert('RGBA')
def img(n,i,cols,w=192,h=192):return assets[n].crop((i%cols*w,i//cols*h,(i%cols+1)*w,(i//cols+1)*h))
def jump(release,walkoff=False):
 seq=[];y=-42 if walkoff else 0;v=0 if walkoff else -13.2
 while len(seq)<90:
  held=len(seq)<release and not walkoff
  if not held and not walkoff:v=max(-13.2*.62,v)
  v=min(18,v+(.38 if held and abs(v)<1.25 else .62 if v<0 else .84));y+=v
  if y>=0:break
  p=round(max(67,min(89,78+11*v/(12.8 if v<0 else 17))))
  seq.append((y,v,p))
 return seq
def bare_key(t,p,v,remaining,walkoff):
 if v<0 and not walkoff:
  return 4 if v>-2 else min(t//4,3)
 return 9 if remaining<=2 else 8 if remaining<=5 else 7 if remaining<=7 else 5 if v<4 else 6
def neutral(t):
 return (img('empty-runtime',BARE_IDLE+1+(t%108)*6//108,16),img('cels',mapping['CELLS'][(t%108)*32//108],20))
def gait(t,d,run):
 cycle=132 if run else 66;i=round((d%cycle)*32/cycle)%32//2+(16 if run else 0)
 return img('gait',i+32,16),img('gait',i,16)
seq=[]
for t in range(108):seq.append(('Idle / six breath samples',0,0,*neutral(t),151,1))
travel=0
for t in range(64):
 travel+=2.2;seq.append(('Walk / distance 66',0,travel,*gait(t,travel,False),151,1))
for t in range(72):
 travel+=4.5;seq.append(('Run / distance 132',0,travel,*gait(t,travel,True),151,1))
for rel,woff in [(999,False),(1,False),(999,True)]:
 for t in range(12):seq.append(('Ready',-42 if woff else 0,travel,*neutral(t),151,1))
 f=jump(rel,woff)
 label='Walk-off / no launch' if woff else 'Stationary short tap' if rel==1 else 'Stationary full jump'
 for t,(y,v,p) in enumerate(f):
  slot=bare_key(t,p,v,len(f)-t,woff)
  a=img('empty-runtime',JUMP_FIRST+slot,16);b=img('cels',mapping['CELLS'][p],20)
  seq.append((label+f' · J{slot+1:02} / C{mapping["CELLS"][p]}',y,travel,a,b,151,1))
 for t in range(8):
  a=img('empty-runtime',JUMP_FIRST+10+(t>=3),16);b=img('cels',30+(t>=3),20);seq.append(('Land / impact then recovery',0,travel,a,b,151,1))
 for t in range(20):seq.append(('Ready',0,travel,*neutral(t),151,1))
for hit,name,start,n,h in [(1,'palm',0,17,192),(2,'followups',0,17,224),(3,'followups',17,24,224)]:
 for t in range(n):
  a=neutral(t)[0];b=img(name,start+t,6,288,h)
  seq.append((f'Original combo {hit} age {t:02} / armed only',0,travel,a,b,h-41,.76))
 for t in range(15):seq.append(('Return to ready',0,travel,*neutral(t),151,1))
w,h=844,390;ground=318
font=lambda n:ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',n)
ff=subprocess.Popen(['ffmpeg','-hide_banner','-loglevel','error','-y','-f','rawvideo','-pix_fmt','rgb24','-s',f'{w}x{h}','-r','60','-i','-','-c:v','libx264','-pix_fmt','yuv420p','-crf','18',str(P/'full-cel-normal-speed.mp4')],stdin=subprocess.PIPE)
for label,y,travel,a,b,bpivot,bscale in seq:
 outim=Image.new('RGB',(w,h),'#253745');d=ImageDraw.Draw(outim)
 d.text((10,6),label,font=font(16),fill='#f0e5d8')
 d.text((10,28),'60Hz offline atlas sample • full source gait and combo frames • original phase mapping',font=font(12),fill='#c8d9da')
 for panel,(lab,s,piv,scale) in enumerate([('Bare • new CEL runtime atlas',a,151,1),('Armed • same CEL skin',b,bpivot,bscale)]):
  x=panel*422;d.rectangle((x+3,50,x+419,384),fill='#a2b2b4');d.text((x+11,55),lab,font=font(14),fill='#223a45')
  d.rectangle((x+3,ground,x+419,383),fill='#405563');d.line((x+3,ground,x+419,ground),fill='#e3cb92',width=2)
  for i in range(-1,15):
   xx=round(x+i*32-travel%32)
   if x+4<xx<x+417:d.line((xx,ground,xx,ground+15),fill='#7f979e')
  if scale!=1:s=s.resize((round(s.width*scale),round(s.height*scale)),Image.Resampling.LANCZOS)
  outim.paste(s,(x+211-s.width//2,round(ground+y-piv*scale)),s)
 ff.stdin.write(np.asarray(outim).tobytes())
ff.stdin.close();assert ff.wait()==0
# Exact fully packed J keys at display pixel scale for additional visual inspection.
sheet=Image.new('RGB',(12*95+116,285),'#d8dbd3');d=ImageDraw.Draw(sheet)
d.text((7,3),'Final packed 12-slot airborne sequence — canonical original CEL poses, NO image generation',font=font(18),fill='#162c34')
for i,j in enumerate(J):
 x=116+i*95;d.text((x+1,30),f'J{i+1:02}/C{j}',font=font(11),fill='#162c34')
 for r,g in enumerate(('bare','armed')):
  yy=47+r*116;d.rectangle((x,yy,x+94,yy+115),fill='#9cafb1')
  s=img('empty-runtime',JUMP_FIRST+i,16) if g=='bare' else img('cels',j,20)
  s=s.crop((48,48,145,166));sheet.paste(s,(x,yy),s)
  if i==0:d.text((5,yy+52),g,font=font(14),fill='#162c34')
sheet.save(P/'full-cel-jump-contact.png')
print('normal speed frames',len(seq),flush=True)
