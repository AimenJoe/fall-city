from PIL import Image, ImageDraw, ImageFont
from pathlib import Path
P=Path(__file__).parent
identity=Image.open(P.parent.parent/'fall-motion-input/gemini/guide-idle-gemini.webp').convert('RGB').crop((540,30,805,735))
font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',24)
small=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',18)
# Original artist-authored pose construction. Relative pelvis (0,0); no pose from another game.
# Coordinates head, shoulder, each elbow/wrist, knee/ankle/toe. Side-on right-facing.
poses={
 'J01-launch':dict(head=(32,-205),sh=(22,-140),fararm=((30,-135),(91,-96),(87,-162)),neararm=((13,-136),(-47,-51),(-104,-70)),farleg=((-5,0),(59,111),(33,235),(70,249)),nearleg=((0,0),(-39,140),(-64,269),(-39,294))),
 'J02-rise':dict(head=(20,-207),sh=(14,-144),fararm=((23,-139),(84,-96),(121,-127)),neararm=((8,-139),(-43,-64),(18,-33)),farleg=((-3,0),(84,83),(32,191),(67,214)),nearleg=((2,0),(-33,115),(-70,231),(-33,253))),
 'J03-apex':dict(head=(6,-207),sh=(-8,-144),fararm=((0,-139),(-55,-71),(-25,-13)),neararm=((-15,-139),(57,-75),(96,-120)),farleg=((-3,0),(-6,110),(-73,182),(-31,203)),nearleg=((2,0),(88,69),(21,168),(63,190))),
 'J04-descent':dict(head=(23,-205),sh=(15,-143),fararm=((23,-137),(-42,-70),(-104,-83)),neararm=((8,-138),(85,-79),(143,-82)),farleg=((-4,0),(-32,130),(-24,252),(14,267)),nearleg=((2,0),(63,122),(67,250),(107,261))),
}
def draw_pose(name,o):
 im=Image.new('RGB',(800,800),'#eeeae2');d=ImageDraw.Draw(im)
 # left identity reference, right blue/orange anatomical guide; not final art
 identity.thumbnail((250,650));im.paste(identity,(35,75));d.line((350,60,350,750),fill='#aaa49b',width=2)
 d.text((35,25),'IDENTITY',fill='#293847',font=font);d.text((390,25),name,fill='#293847',font=font)
 d.text((388,60),'POSE ONLY',fill='#293847',font=small)
 ox,oy=563,401;scale=1.05
 def xy(p):return (round(ox+p[0]*scale),round(oy+p[1]*scale))
 def line(ps,c,w):d.line([xy(p) for p in ps],fill=c,width=w,joint='curve')
 def dot(p,r,c):x,y=xy(p);d.ellipse((x-r,y-r,x+r,y+r),fill=c)
 for k in ['fararm','farleg']:
  v=o[k];line(v,'#ae7450',29 if 'leg' in k else 21)
  for i,p in enumerate(v[1:-1]):dot(p,11,'#d9b27d')
 sh=o['sh']; head=o['head'];line([(0,0),sh],'#344f65',60);dot((0,0),31,'#344f65');line([sh,head],'#344f65',25)
 x,y=xy(head);d.ellipse((x-34,y-42,x+37,y+42),fill='#344f65');d.polygon([(x+20,y+3),(x+61,y+12),(x+28,y+22)],fill='#344f65')
 for k in ['neararm','nearleg']:
  v=o[k];line(v,'#24384f',29 if 'leg' in k else 21)
  for p in v[1:-1]:dot(p,10,'#607d8b')
  dot(v[-1],10,'#24384f')
 d.text((386,741),'RIGHT-FACING · blue near / tan far',fill='#4f5559',font=small)
 im.save(P/f'{name}-guide.png')
for name,o in poses.items():draw_pose(name,o)
