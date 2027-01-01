"""Render a diagnostic contact sheet from the replay, not a replacement atlas."""
from pathlib import Path
import os,subprocess as sp
from PIL import Image, ImageDraw,ImageFont
here=Path(__file__).resolve().parent
root=Path(os.environ['CEL_OUT'])
font='/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc'
def label(x,y,msg,size,color='#f5eddb'):
    draw.text((x,y),msg,font=ImageFont.truetype(font,size,index=1),fill=color,anchor='lm')
ink='#94dace';gold='#f7bb74'
sheet=Image.new('RGB',(1750,866),'#11212d')
draw=ImageDraw.Draw(sheet)
label(25,38,'첫 가로베기    /    손과 칼끝이 적에 닿은 뒤, 몸은 어디까지 돌아가는가',31)
label(25,85,'568 × 320  ·  헛스윙에서 같은 시점을 2배 확대  ·  실제 판정과 입력은 동일  ·  게임 미적용',22,ink)
for i,tag in enumerate(['P1   준비','P2   회전','P3   접촉','P4   통과','P6   회수','P7   마무리','P9   연결','F0   2타']):
    label(25+214*i,136,tag,19,gold if i in [2,3] else '#ebedeb')
for n,k in enumerate('ABC'):
    top=170+n*209
    label(25,top+12,['A    기존 리그','B    팔 뻗기만 0.99 → 0.96','C    낮은 준비와 빠른 몸통 회전  ·  접촉 순간 손과 칼끝 고정'][n],21,ink if n==0 else gold)
    raw=sp.check_output(['ffmpeg','-loglevel','error','-threads','1','-i',str(root/f'568-2100-{k}'/'raw.mkv'),'-frames:v','13','-threads','1','-f','rawvideo','-pix_fmt','rgb24','-'])
    size=568*320*3
    for i,idx in enumerate([3,5,6,7,8,9,10,12]):
        f=Image.frombytes('RGB',(568,320),raw[idx*size:(idx+1)*size])
        sheet.paste(f.crop((206,133,312,210)).resize((212,154),Image.Resampling.NEAREST),(23+214*i,top+35))
label(25,827,'명중 때는 P3가 4프레임 동안 보인다.  B는 이 순간에만 달라진다.  C도 P9부터는 기존 동작으로 돌아간다.',21,ink)
sheet.save(here/'Cut-poses.png')
# Shape-only reference, no effects, no donated/rejected images.
ref=Image.new("RGB",(1440,532),"#dfdfd7")
C=Image.open(root/'C.png')
for j,i in enumerate((1,2,3,4,6,7)):
    x=i%6*288;y=i//6*192
    cel=C.crop((x+38,y+35,x+278,y+168)).resize((480,266),Image.Resampling.LANCZOS)
    ref.paste(cel,(j%3*480,j//3*266),cel.getchannel('A'))
ref.save(here/'Motion-only.png')
