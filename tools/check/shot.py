import io,base64,json,sys,zlib
from PIL import Image
from playwright.sync_api import sync_playwright
def send(name,b):
 t=base64.b64encode(b).decode()
 for i in range(0,len(t),1500):
  c=t[i:i+1500];print('@@',name,i//1500,zlib.crc32(c.encode()),c)
 print('@@ END',name,(len(t)+1499)//1500,flush=True)
def jpg(im,q):
 b=io.BytesIO();im.save(b,'JPEG',quality=q);return b.getvalue()
HOLD='''(()=>{const R=window.requestAnimationFrame.bind(window),P=performance.now.bind(performance),D=Date.now;
let held=false,q=[],vt=0,vd=0;
window.requestAnimationFrame=f=>held?(q.push(f),0):R(t=>held?q.push(f):f(t));
performance.now=()=>held?vt:P();Date.now=()=>held?vd:D();
window.hold=()=>{vt=P();vd=D();held=true};
window.step=async n=>{for(let i=0;i<n;i++){vt+=1000/60;vd+=1000/60;const c=q;q=[];for(const f of c)f(vt)}
 await new Promise(d=>R(()=>R(d)));return window.fallCityHook}})()'''
PLAN=json.loads(sys.argv[1]);full=json.loads(sys.argv[2])
with sync_playwright() as pw:
 b=pw.chromium.launch(args=['--no-sandbox','--use-angle=swiftshader','--enable-unsafe-swiftshader'])
 for bell,run,keys in PLAN:
  c=b.new_context(viewport=dict(width=844,height=390),device_scale_factor=2);p=c.new_page()
  save=f'v=1\nat=g\nbell={bell}\nbells=65535\n';conf='v=1\nlearned=63\nhide_tips=1\n'
  p.add_init_script(HOLD+f";localStorage.setItem('fallcity.save',{json.dumps(save)});localStorage.setItem('fallcity.settings',{json.dumps(conf)})")
  p.goto('http://127.0.0.1:8389/play/')
  p.wait_for_function('()=>document.querySelector("#cover.done")&&fallCityState.menu===1',timeout=60000)
  r=p.evaluate('fallCityRows')['이어하기'];p.mouse.click((r['x']+r['w']/2)*844,(r['y']+r['h']/2)*390)
  p.wait_for_function('()=>fallCityState.menu===0',timeout=20000)
  p.mouse.move(420,389);p.evaluate('hold()');p.wait_for_timeout(300);p.evaluate('step(30)')
  for k in keys:p.keyboard.down(k)
  p.evaluate(f'step({run})');p.keyboard.down('i');p.evaluate('step(4)');p.keyboard.up('i')
  kept=[]
  for k in range(20):
   s=p.evaluate('step(3)');raw=p.screenshot();kept.append((Image.open(io.BytesIO(raw)).convert('RGB'),s))
   if [bell,run,k] in full:
    for _ in range(3):send(f'full-{bell}-{run}-{k}.png',raw)
  print('AT',bell,run,[(k,round(s['x']),round(s['y']),round(s['vx'],1),s['hanging']) for k,(_,s) in enumerate(kept)],flush=True)
  W,H=422,195;sheet=Image.new('RGB',(W*4,H*5))
  for i,(im,_) in enumerate(kept):sheet.paste(im.resize((W,H),Image.LANCZOS),(i%4*W,i//4*H))
  if not full:send(f'sheet-{bell}-{run}-{len(keys)}{keys[0][5]}.jpg',jpg(sheet,82))
  c.close()
