import sys,io,base64,time,json
from PIL import Image
from playwright.sync_api import sync_playwright
mode=sys.argv[1];touch=mode=='touch'
def send(name,im,q=80):
 b=io.BytesIO();im.save(b,'JPEG',quality=q);t=base64.b64encode(b.getvalue()).decode()
 print('@@BEGIN',name)
 for i in range(0,len(t),4000):print('@@'+t[i:i+4000])
 print('@@END',flush=True)
with sync_playwright() as pw:
 b=pw.chromium.launch(args=['--no-sandbox','--use-angle=swiftshader','--enable-unsafe-swiftshader'])
 for bell in (0,2,3,4,6,8,9,10):
  c=b.new_context(viewport=dict(width=844,height=390),has_touch=touch,is_mobile=touch);p=c.new_page()
  save=f'v=1\nat=g\nbell={bell}\nbells=65535\n';conf='v=1\nlearned=63\nhide_tips=1\n'
  p.add_init_script(f"localStorage.setItem('fallcity.save',{json.dumps(save)});localStorage.setItem('fallcity.settings',{json.dumps(conf)})")
  p.goto('http://127.0.0.1:8389/play/')
  p.wait_for_function('()=>document.querySelector("#cover.done")&&fallCityState.menu===1',timeout=60000)
  r=p.evaluate('fallCityRows')['이어하기'];x,y=(r['x']+r['w']/2)*844,(r['y']+r['h']/2)*390
  p.touchscreen.tap(x,y) if touch else p.mouse.click(x,y)
  p.wait_for_function('()=>fallCityState.menu===0',timeout=20000);p.wait_for_timeout(500)
  cv=p.locator('canvas')
  def f(k,i,x,y):cv.dispatch_event('pointer'+k,dict(pointerType='touch',pointerId=100+i,clientX=x,clientY=y))
  kept=[];t0=time.time();n=0;side=1
  def stick(sx,sy):
   if touch:f('move' if n else 'down',1,87+39*sx,318-39*sy)
  while time.time()-t0<16 and len(kept)<24:
   if time.time()-t0>8:side=-1
   if touch:stick(side*.75,.75)
   else:
    p.keyboard.up('ArrowRight');p.keyboard.up('ArrowLeft');p.keyboard.down('ArrowRight' if side>0 else 'ArrowLeft');p.keyboard.down('ArrowUp')
   n+=1
   if touch:f('down',2,783,218);p.wait_for_timeout(50);f('up',2,783,218)
   else:p.keyboard.down('i');p.wait_for_timeout(50);p.keyboard.up('i')
   for k in range(3):
    p.wait_for_timeout(90)
    s=p.evaluate('window.fallCityHook')
    if s and not s['ground']:
     kept.append((Image.open(io.BytesIO(p.screenshot())).convert('RGB'),s))
   if touch:f('down',3,696,335);p.wait_for_timeout(50);f('up',3,696,335)
   else:p.keyboard.down('Space');p.wait_for_timeout(50);p.keyboard.up('Space')
   p.wait_for_timeout(60)
  print(bell,len(kept),[(round(s['x']),round(s['y']),round(s['vx'],1),s['hanging']) for _,s in kept],flush=True)
  if kept:
   W,H=422,195;sheet=Image.new('RGB',(W*4,H*((len(kept)+3)//4)))
   for i,(im,_) in enumerate(kept):sheet.paste(im.resize((W,H),Image.LANCZOS),(i%4*W,i//4*H))
   send(f'{mode}-{bell}.png',sheet)
  c.close()
