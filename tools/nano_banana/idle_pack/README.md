# 빈손 길잡이 / 대기 한 자세

2027-01-01 사용자 승인. Gemini Nano Banana 3에서 Dot이 기존 정측면과 걷기 첫 장을 참조해 생성한 WebP다. 전달 커밋 750461fa7b99dc3008677a9df3e2254bf692e15e에서 ../gait_original/idle-gemini.webp만 바이트 그대로 보존했다. 원본 SHA256 c1331d179784f50065c55bfebb380c75cbc706518f59a7a98ace7f766e6dbaeb, 1344×756, 523348 bytes.

**idle.png** 한 칸만 빈손 지상 대기에 사용한다. 192² straight RGBA, 피벗 (96,151), 아래 41, 알파 128 기준 너비 21·높이 72. 약간 돌아선 몸통과 오른쪽 시선을 유지한다. 검·갈고리·목도리 없음. 기존 투구와 눈 덧그림이 이 칸에 중복되지 않도록 한다. 공중·무장·획득·상호작용·정지 전환·물리 또는 전체 대기 애니메이션을 대체하는 자료가 아니다.

증거판 proof.png 왼쪽 두 칸은 단순 축소와 접지 보정 후의 4배 확대다. 나머지는 gait-bare.png 걷기 16칸, 달리기 16칸의 인물 영역이다. #159 5125a8f14ed98e1abc11e5fc57508c76308fd981의 gait-runtime.png 하단과 RGBA 일치 확인. 걷기 높이 71–73, 달리기 68–70. 가상 비교로 게임 실기 검증 전이다.

배경과 양다리 사이 밝은 면을 분리하여 투구 내부의 크림색을 보호했다. 전체 체형은 동일 배율 30/276. 원근에 따라 먼 부츠가 두 픽셀 떠서 먼 다리만 원본 y456 아래에서 최대 13px(셀 1.41px) 내렸다. 가까운 부츠가 겹치는 곳은 앞면을 유지했다. 두 밑창은 y150에서 끝난다. 눈과 상체는 보정 전과 동일하다. 달리다 멈출 때 어깨 각도와 팔이 바뀌는 순간을 확인하고, 시각 확대는 발 피벗에서 별도 시험한다.

Node 24.22.3, sharp 0.35.5, libvips 8.18.7. 이 폴더에서 실행한다. ../gait_pack/mask.cjs 및 ../gait_pack/gait-bare.png 필요. check.cjs의 두 번째 인수로 선택적으로 gait-runtime.png 경로를 넘기면 실제 빈손 행도 대조한다.

```sh
sha256sum -c SHA256SUMS
out=$(mktemp -d)
node idle.cjs "$out"
node check.cjs "$out"
for f in idle.png idle.json proof.png; do cmp "$f" "$out/$f"; done
```
