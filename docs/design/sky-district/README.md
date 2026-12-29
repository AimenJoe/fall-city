# 첫 도시의 빛과 길잡이

[미술 자료실 #63](https://github.com/AimenJoe/fall-city/pull/63)의 봉합모 A안에서 황동 챙과 붉은 천을 가져왔다. 기존 CEL 동작을 유지하고 투구의 회전과 기울기를 따라 장식을 붙였다. 목도리 끝의 밝은 기움 자국은 비 오는 시장에서 방향을 읽는 단서다. 주인공과 복식의 최종 선택은 열어 둔다.

## 탐험 화면

로컬 개발 빌드에서 WebKit 모바일 화면(844×390)으로 촬영했다. 실물 기기에서 확인할 때는 이동 중에 배경과 상호작용 대상을 구분할 수 있는지 본다.

### 회랑 · A와 E
구름 너머의 수로와 권양기가 도시의 높이를 보여 준다. 밝은 석재 앞에서 헬멧과 목도리의 경계를 본다.

![회랑](court.png)

### 시장 · B와 C
비와 유리 수조 사이로 가게의 불빛이 이어진다. 중앙은 어둡게 남겨 집게의 공격 예고를 드러낸다.

![시장](market.png)

### 종탑 · D와 F
장미창 뒤의 노을과 양쪽의 큰 종이 공간을 감싼다. 전경에서 움직일 수 있는 작은 종과 걸쇠를 찾는다.

![종탑](bell.png)

## 제작 기록

[원본 세 장을 이은 그림](plates.png)은 자료용이다. 실행 파일에는 1024×1536 색인 PNG 한 장을 넣고 방마다 색과 빛을 조절한다. 화면 비율에 따라 배경을 잘라 채우며 가장자리 두 픽셀을 비워 인접한 그림이 섞이지 않게 한다. 갈고리 줄과 출입구는 기존 좌표에 남긴다. 연습장과 메뉴의 배경은 유지한다.

저장소 최상위에서 배경과 헬멧 기준점을 다시 만들 때 다음 명령을 쓴다.

```sh
ffmpeg -i docs/design/sky-district/plates.png -filter_complex 'split[a][b];[a]palettegen=reserve_transparent=0[p];[b][p]paletteuse=dither=bayer:bayer_scale=4' -frames:v 1 assets/district.png
CEL_OUT=/tmp/brow66 blender -b -t 2 --python-exit-code 1 -P tools/hero_motion/rig/bake.py -- anchors
CEL_OUT=/tmp/brow66 python3 tools/hero_motion/rig/pack.py --anchors
```
