"""Read only the completed lossless replays. No retiming of game frames."""
import os, subprocess as sp, json
from pathlib import Path
from PIL import Image, ImageDraw,ImageFont
import numpy as np
root=Path(os.environ['CEL_OUT'])
here=Path(__file__).resolve().parent
font='/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc'
def text(im,x,y,msg,size,color='#fff5df'):
    ImageDraw.Draw(im).text((x,y),msg,font=ImageFont.truetype(font,size,index=1),fill=color,anchor='lm')
def canvas(w,h):return Image.new('RGB',(w,h),'#10202e')
def video(path,w,h):
    return sp.Popen(['ffmpeg','-loglevel','error','-y','-f','rawvideo','-pix_fmt','rgb24','-s',f'{w}x{h}','-r','60','-i','-','-an','-threads','2','-c:v','libx264','-crf','20','-preset','medium','-pix_fmt','yuv420p','-movflags','faststart',str(path)],stdin=sp.PIPE)
def compare(w,h):
    accent='#eabf72'; other='#99dbd5'
    labels=['A    기존 동작','B    접촉 때 팔만 조금 굽힘','C    낮은 준비와 몸통 회전']
    stats=[]
    full=video(here/f'Cut-{w}.mp4',w,3*(h+34)+46)
    zoom=video(here/'Cut-close.mp4',720,1110) if w==568 else None
    for x in [2100,2220]:
        names='ABC'
        dirs=[root/f'{w}-{x}-{k}' for k in names+'R']
        dirs[-1]=root/f'{w}-{x}-release'
        times=[json.loads((d/'timeline.json').read_text()) for d in dirs]
        assert all(t==times[0] for t in times)
        poses=[r[6] for r in times[0]]
        assert poses.count('P3')==(1 if x==2100 else 4)
        assert poses[poses.index('P4'):poses.index('F0')]==['P4','P6','P7','P9','P9']
        phase='헛스윙' if x==2100 else '명중 · 정지 3틱'
        header=f'1타 → 2타    /    {phase}'
        streams=[sp.Popen(['ffmpeg','-threads','1','-loglevel','error','-i',str(d/'raw.mkv'),'-threads','1','-pix_fmt','rgb24','-f','rawvideo','-'],stdout=sp.PIPE) for d in dirs]
        frames=[]; magnified=[]
        for j,pose in enumerate(poses):
            images=[Image.frombytes('RGB',(w,h),s.stdout.read(w*h*3)) for s in streams]
            def diff(a,b):
                pix=np.abs(np.array(images[a],dtype=np.int16)-np.array(images[b],dtype=np.int16)).max(axis=2)
                return int((pix>=24).sum())
            stats.append((x,j,pose,diff(0,1),diff(0,2),diff(0,3)))
            board=canvas(w,3*(h+34)+46)
            text(board,14,22,header,18)
            text(board,w-178,22,f'{w}   /   1×   리그 실험',15,other)
            if zoom:
                close=canvas(720,1110)
                text(close,20,32,header,26);text(close,454,32,'3배 확대  ·  리그 실험',21,other)
            for n,label in enumerate(labels):
                top=46+n*(h+34)
                text(board,14,top+16,label,16,accent if n else other)
                board.paste(images[n],(0,top+34))
                if zoom:
                    y=60+n*350
                    text(close,20,y+23,label,23,accent if n else other)
                    close.paste(images[n].crop((145,122,385,222)).resize((720,300),Image.Resampling.NEAREST),(0,y+48))
            frames.append(board.tobytes())
            if zoom:magnified.append(close.tobytes())
            if x==2220 and j==6 and w==568: close.save(root/'held.png')
        for s in streams:assert s.wait()==0
        # Three normal-speed repeats, separated by a twelve-frame slate.
        for enc,row,size in [(full,frames,(w,3*(h+34)+46)),(zoom,magnified,(720,1110))]:
            if not enc:continue
            slate=canvas(*size)
            text(slate,22,size[1]//2,header,24,other)
            for repeat in range(int(os.environ.get('REPEATS','3'))):
                for frame in row:enc.stdin.write(frame)
                for _ in range(12):enc.stdin.write(slate.tobytes())
    for enc in (full,zoom):
        if enc:enc.stdin.close();assert enc.wait()==0
    (here/f'delta-{w}.csv').write_text('start_x,frame,pose,A_B,A_C,A_release\n'+'\n'.join(','.join(map(str,r)) for r in stats)+'\n')
    for r in stats:
        if r[0]==2100 and r[1] in range(3,12):print(w,*r,flush=True)
for pair in [(568,320),(844,390)]:
    if str(pair[0])==os.getenv("ONLY",str(pair[0])): compare(*pair)
