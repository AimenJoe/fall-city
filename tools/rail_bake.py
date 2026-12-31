from playwright.sync_api import sync_playwright
from pathlib import Path
import base64, sys, shutil
with sync_playwright() as pw:
 b=pw.chromium.launch(executable_path=shutil.which('chromium'),args=['--no-sandbox'])
 p=b.new_page()
 p.set_content(Path(sys.argv[1]).read_text())
 p.wait_for_selector('button[aria-pressed=true]')
 data=p.evaluate("""()=>{let a=document.createElement('canvas');a.width=560;a.height=272;let c=a.getContext('2d');c.drawImage(car(true),0,0,280,128);c.drawImage(car(false),280,0,280,128);
 box(c,0,129,560,11,ink);box(c,0,129,560,2,brass);for(let x=0;x<560;x+=28)box(c,x,134,16,2,edge);
 for(let x=0;x<560;x+=140){box(c,x,139,7,133,ink);c.save();c.translate(x,139);c.rotate(-.84);box(c,-2,0,5,184,ink);c.restore()}
 return a.toDataURL()}""")
 Path('assets/express.png').write_bytes(base64.b64decode(data.split(',')[1]))
 b.close()
