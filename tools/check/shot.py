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
 for bell,run in ((6,30),(6,250),(3,30),(3,300),(8,30),(8,300),(4,30),(9,30)):
  c=b.new_context(viewport=dict(width=844,height=390),has_touch=touch,is_mobile=touch,device_scale_factor=2);p=c.new_page()
  save=f'v=1\nat=g\nbell={bell}\nbells=65535\n';conf='v=1\nlearned=63\nhide_tips=1\n'
  p.add_init_script(f"localStorage.setItem('fallcity.save',{json.dumps(save)});localStorage.setItem('fallcity.settings',{json.dumps(conf)})")
  p.goto('http://127.0.0.1:8389/play/')
  p.wait_for_function('()=>document.querySelector("#cover.done")&&fallCityState.menu===1',timeout=60000)
  r=p.evaluate('fallCityRows')['이어하기'];x,y=(r['x']+r['w']/2)*844,(r['y']+r['h']/2)*390
  p.touchscreen.tap(x,y) if touch else p.mouse.click(x,y)
  p.wait_for_function('()=>fallCityState.menu===0',timeout=20000);p.wait_for_timeout(500)
  cv=p.locator('canvas')
  def f(k,i,x,y):cv.dispatch_event('pointer'+k,dict(pointerType='touch',pointerId=100+i,clientX=x,clientY=y))
  kept=[]
  p.keyboard.down('ArrowRight');p.wait_for_timeout(run);p.keyboard.down('ArrowUp');p.wait_for_timeout(30)
  p.keyboard.down('i');p.wait_for_timeout(60);p.keyboard.up('i')
  for k in range(14):
   kept.append((Image.open(io.BytesIO(p.screenshot())).convert('RGB'),p.evaluate('window.fallCityHook')))
  print(bell,len(kept),[(round(s['x']),round(s['y']),round(s['vx'],1),s['hanging']) for _,s in kept],flush=True)
  if kept:
   W,H=422,195;sheet=Image.new('RGB',(W*4,H*((len(kept)+3)//4)))
   for i,(im,_) in enumerate(kept):sheet.paste(im.resize((W,H),Image.LANCZOS),(i%4*W,i//4*H))
   send(f'{mode}-{bell}-{run}.png',sheet)
   for i,(im,s) in enumerate(kept):
    if s and s['hanging'] and not s['ground'] and i<9:send(f'full-{bell}-{run}-{i}.png',im,93)
  c.close()
