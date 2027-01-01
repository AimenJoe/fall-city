"""Diagram of the opening slice. From repository root supply src/hook/open.txt."""
from pathlib import Path
from html import escape
import sys
a=[list(l) for l in Path(sys.argv[1]).read_text().splitlines() if l]
# station.rs transfer, concourse, Search, pre-bell. Cropped to columns 0..26.
for x in range(1,21):
 for y in range(27,46):
  a[y][x]='#' if (y==35 and x<16) or (y==42 and x>=4) or (y==34 and x==9) or y==27 or x==20 else '.'
for x in range(20,27):
 for y in range(36,43):
  a[y][x]='#' if x==26 or y>=42-min((x-20)//2,2) else '.'
for x in range(21,27):a[45][x]='#'
for x in range(24,27):a[49][x]='='
for y in range(43,50):a[y][4]='#'
for x in range(1,3):a[54][x]='#'
for x in range(18,27):
 for y in (52,53):a[y][x]='.'
a[54][26]='#'
for y in range(46,54):a[y][23]='#'
Path('collision.txt').write_text(''.join(f'{i:02} '+''.join(a[i][:27])+'\n' for i in range(29,56)))
P='#102033';I='#f6f2e6';G='#ffce74';B='#60d8ef';R='#ff8976';D='#a9bed1';W='#d9e6ec';L='#93e4b3'
s=['<svg xmlns="http://www.w3.org/2000/svg" width="1440" height="2210" viewBox="0 0 1440 2210"><defs><pattern id="grid" width="44" height="44" patternUnits="userSpaceOnUse"><path d="M44 0H0V44" fill="none" stroke="#24394c" stroke-width="1.3"/></pattern>']
for i,c in enumerate([G,B,R,L,D]):s.append(f'<marker id="arr{i}" markerWidth="2.6" markerHeight="2.6" refX="2.3" refY="1.3" orient="auto"><path d="M0 0L2.6 1.3 0 2.6Z" fill="{c}"/></marker>')
s.append('</defs><g font-family="Noto Sans CJK KR,sans-serif">')
def rect(x,y,w,h,c,r=0):s.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{c}" rx="{r}"/>')
def text(x,y,label,size=27,c=I,b=500,align='start'):
 s.append(f'<text x="{x}" y="{y}" font-weight="{b}" font-size="{size}" text-anchor="{align}" fill="{c}">{escape(label)}</text>')
def path(d,c,w=7,dash='',end=True):
 m=('marker-end="url(#arr%d)"'%[G,B,R,L,D].index(c)) if end else ''
 s.append(f'<path d="{d}" fill="none" stroke="{c}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round" stroke-dasharray="{dash or "none"}" {m}/>')
def dot(x,y,num,c,sz=23):
 s.append(f'<circle cx="{x}" cy="{y}" r="{sz}" fill="{c}" stroke="{P}" stroke-width="4"/>')
 text(x,y+9,num,26,P,900,'middle')
def mapview(first,last,top):
 h=(last-first)*44
 rect(98,top,1188,h,'#13293d');rect(98,top,1188,h,'url(#grid)')
 for y in range(first,last):
  for x,i in enumerate(a[y][:27]):
   if i not in '#b=':continue
   X=98+44*x;Y=top+(y-first)*44
   if i=='=':rect(X,Y,43,6,'#7c99b1');continue
   rect(X,Y,43,43,'#924b48' if i=='b' else '#3a5065')
   if a[y-1][x] not in '#b':rect(X,Y,44,5,'#bbced7' if i=='#' else R)
 for y in (35,40,42,48,54):
  if first<=y<last:text(87,top+(y-first)*44+7,str(40*y),22,D,500,'end')
 for x in range(0,27,5):text(98+44*x,top+h+28,str(40*x),21,D,500,'middle')
rect(0,0,1440,2210,P)
text(80,70,'FALL CITY     /     중앙역    ·    첫 사건',28,G,700)
text(1360,70,'동선 검토안     01',26,D,500,'end')
text(80,148,'장갑은 하역장에서, 목도리는 수거대에서',55,I,800)
text(80,200,'현재 충돌 지형과 제안 동선   ·   한 칸 40 월드 단위   ·   숫자는 월드 좌표',27,D)
text(80,274,'현재   /   세 가지 일이 한 층에 몰려 있다',34,I,700)
# Lower detail y=1920..2240, floor=580
mapview(48,56,316)
for x,yy,name,c in [(142,408,'창구',G),(228,475,'손님',G),(330,408,'줄',R),(570,474,'바구니',B)]:
 xx=98+x*1.1;path(f'M{xx} {yy+13}V575',c,3,'5 7',False);text(xx,yy,name+' '+str(x),24,c,700,'middle');rect(xx-9,562,18,18,c,4)
text(859,409,'첫 벽  x640',28,R,700)
text(859,457,'돌턱 너머에서 장갑을 줍고',25,W)
text(859,495,'반납 뒤에는 옆의 줄을',25,W)
text(859,533,'지나가기만 해도 잡는다.',25,W)
text(80,767,'제안   /   먼저 발견할 수도, 부탁을 받고 찾을 수도 있다',35,I,700)
text(1360,766,'미구현',28,R,700,'end')
# y1200...2240. y1400=1040, y1680=1348, y2160=1876. x=98+1.1*x
mapview(30,56,820)
text(182,888,'승강장',30,I,700);text(182,931,'혼자 내려서 동쪽으로',24,D)
path('M195 1011 H430 Q503 868 575 1011 H782 Q827 1011 908 1288',G,8)
dot(195,1010,'1',G)
text(954,1145,'갈림',25,G,700,'middle')
path('M980 1309 Q1068 1171 1184 1238',B,7)
dot(1184,1234,'3',B)
text(1256,972,'짐 하역장',29,B,700,'end')
text(1256,1015,'파란 장갑 조사',24,W,500,'end')
path('M1194 1037V1198',B,3,'5 8',False)
path('M1160 1261L1038 1323H226Q201 1323 201 1363V1819L337 1843',B,7)
path('M904 1289H244 Q177 1289 177 1362V1828',G,6,'12 13')
text(201,1170,'서쪽  ·  창구로',27,G,700)
# return lift, behind counter. offset schematic
path('M228 1844H214V1342H299',L,7,'11 12')
rect(152,1863,115,10,L)
text(352,1487,'서쪽 승강대   +1',30,L,700)
text(352,1570,'다시 오르는 길',25,W)
text(352,1611,'수락 뒤에는 짐칸으로',24,D)
text(352,1652,'반납 뒤에는 수거대로',24,D)
path('M338 1502H258',L,4)
dot(348,1846,'2',G);text(300,1792,'손님 · 반납',27,G,700)
text(249,1718,'창구',25,G,700,'middle')
path('M249 1734V1858',G,3,'6 7',False)
text(879,1789,'첫 벽',26,R,700)
text(879,1832,'신고 뒤에 베기',24,I)
# Laundry pull on visible upper level and fall behind
path('M340 1205H622',L,6,'10 10')
path('M658 1258H566',R,8)
path('M688 1275V1344',R,3,'4 6',False);dot(688,1259,'4',R)
text(556,1131,'수거대',30,R,700,'middle')
text(556,1173,'직접 잡고 왼쪽으로',24,W,500,'middle')
path('M698 1215L818 1179',R,4,'',False)
path('M695 1242L827 1223',R,9,'',False)
path('M840 1237 Q904 1359 913 1507',R,7,'11 12')
text(1038,1435,'단의 집',26,R,700)
text(1038,1473,'뒤로 추락',23,W)
text(958,1638,'하중줄 절단',26,R,700)
text(958,1678,'역은 멈춘다',23,W)
text(958,1718,'집만 떨어진다',23,W)
text(80,2059,'1  도착    →    2  의뢰    →    3  조사    →    2  반납    →    4  수거    →    2  나루 신고',28,I,700)
text(80,2116,'황색   첫 방문',25,G,700);text(335,2116,'청색   선발견·귀환',25,B,700);text(667,2116,'녹색   승강대·재방문',25,L,700);text(1037,2116,'산호색   당김·낙하',25,R,700)
text(80,2175,'밝은 윗선은 기존 발판이다. 집과 줄은 배경 연출이며 착지할 수 없다. 전체 지도 변경은 포함하지 않는다.',23,D)
s.append('</g></svg>')
Path('Station.svg').write_text('\n'.join(s))
