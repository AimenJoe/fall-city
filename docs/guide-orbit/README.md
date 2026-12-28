# 길잡이 · 올려 베기에서 양손 내려찍기로

![왼손이 자루를 받는 순간부터 내려찍기까지](grip.gif)

왼손은 2타가 올라가는 동안 손잡이 뒤쪽에 접근해 10번째 자세에서 자루를 잡는다. 연계하면 검끝이 계속 뒤로 넘어가고 양팔과 몸통이 함께 내려온다. 타격 후 무릎을 굽혀 버틸 때까지 두 손을 붙인다. 2타에서 멈추면 왼손을 놓고 한 손으로 검을 거둔다. 확대 GIF는 느린 검토용이며 타격 순간의 정지 시간을 줄였다.

![연격 자세](actions.gif)

[정상 속도 게임 영상](triple.mp4) · [수정 전후 게임 비교](triple.gif) · [2·3타 투명 시트](followups.png) · [Blender 원본](Followups.blend)

위 GIF는 검광을 뺀 자세 검토용이다. 게임 비교 GIF는 같은 입력을 Chromium에서 한 틱씩 캡처해 24fps로 보여 준다. 위가 한 손, 아래가 양손이다. 비교는 2타 직전부터 시작한다. 영상은 60fps로 인코딩했다. 실기 성능 측정값은 아니다.

## 이번 시안 실행

‘갈고리로 놀기’에서 CEL 길잡이로 집게 앞에 선다. 검 버튼이나 J를 누르고, 1타와 2타가 맞아 멈출 때마다 한 번씩 더 누른다.

[PR #23의 기준 커밋](https://github.com/AimenJoe/fall-city/commit/6fd1fa2ccbc4586285f121238e3a553687d2228e)을 별도 폴더에 준비하고 ART에 이 문서가 있는 폴더의 절대 경로를 지정한다. triple.patch는 1타를 포함하므로 이전 palm.patch와 중복 적용하지 않는다.

```sh
git apply --check "$ART/triple.patch"
git apply "$ART/triple.patch"
cp "$ART/cut.png" assets/hook/palm.png
cp "$ART/followups.png" assets/hook/
cargo test --locked
cargo build --release --locked --target wasm32-unknown-unknown
python3 tools/assemble_web.py
```

dist/play-offline.html을 연다. 개발 시안의 Rust 코드는 직전 3연격 패치와 같으며 당시 테스트 108개가 통과했고 수동 관찰 1개는 제외했다. 이번에는 2·3타 시트를 교체하고 WASM을 다시 빌드했다. Chromium과 WebKit 모바일 에뮬레이션에서 검 버튼으로 3연격을 확인했다. 적중 정지는 5·6·10틱이었다. PR의 Web CI는 패치를 적용하지 않는다.

## 2·3타 편집

Blender 4.3에서 Followups.blend의 1~17번은 올려 베기, 18~41번은 내려찍기다. 타격 시점은 4번과 24번이다. 시트는 6열 7행에 288×224 셀을 사용하며 발 기준점은 (144,183)이다. 맨 끝 한 칸은 비어 있다.

원본을 다시 생성하려면 이 폴더의 복사본에서 아래 명령을 실행한다. 기존 Blender 파일과 시트를 덮어쓴다. sheet.sh는 ImageMagick 7을 사용한다.

```sh
blender -b --factory-startup --python-exit-code 1 -P followups.py
bash sheet.sh
```

audit_followups.py는 41개 자세의 지지점, 지면 침범, 칼날 교차, 검 방향과 두 동작의 연결을 검사한다. 2타 10~12번과 3타 1~13번에서 왼손이 오른손 기준 자루 축을 따라 0.183 m 뒤에 있는지 확인한다. 두 손과 양쪽 팔뚝의 헬멧 관통도 검사한다. gripclose.py는 Followups.blend에서 확대 검토용 프레임을 렌더링한다. 손에 장착된 물체와 목도리는 교차 검사에서 제외한다.

---

## 이전 시안 · 첫 타만 교체한 실험

![단타와 선입력 3연격](gameplay.gif)

위는 한 번만 눌러 검을 거두는 모습이고 아래는 적중 정지 중 다음 타를 예약한 모습이다. 실제 Rust/WASM 개발 빌드의 Chromium 화면을 60Hz 한 틱씩 캡처해 확대하고 초당 24장으로 재생했다. 위쪽은 단타가 끝난 뒤 마지막 화면을 유지한다. [정상 속도 전체 화면](combo.mp4)은 초당 60장으로 인코딩했다. 기기 성능 측정용 영상은 아니다.

‘갈고리로 놀기’의 CEL 길잡이로 집게 앞에서 지상 공격을 한 번 누른다. 첫 타가 맞아 멈출 때와 두 번째 타가 맞아 멈출 때 각각 공격을 한 번 더 누르면 3연격이 된다. 키보드는 J를 쓴다.

### 시안 재현

[PR #23 기준 커밋](https://github.com/AimenJoe/fall-city/commit/6fd1fa2ccbc4586285f121238e3a553687d2228e)의 깨끗한 별도 작업 폴더에서 실행한다. ART는 이 문서가 있는 폴더의 절대 경로로 지정한다.

```sh
git apply --check "$ART/palm.patch"
git apply "$ART/palm.patch"
cp "$ART/cut.png" assets/hook/palm.png
cargo test --locked
cargo build --release --locked --target wasm32-unknown-unknown
python3 tools/assemble_web.py
```

dist/play-offline.html을 연다. 이 패치는 첫 지상 가로 베기에만 17개 셀을 적용한다. 공격 나이 3에서 첫 타격, 선입력 연결 시 11에서 다음 타로 전환한다. 첫 타의 나머지 회수 자세는 연계하지 않았을 때만 끝까지 보인다. 2·3타와 다른 행동은 기존 그림을 유지한다.

시안 빌드에서 Rust 테스트 107개 통과, 수동 관찰용 1개 제외. Chromium과 WebKit 모바일 에뮬레이션에서 검 버튼으로 연계했을 때 적중 정지가 각각 5·6·10틱이었다. PR의 Web 검사는 문서 패치를 적용하지 않으므로 이 로컬 검증과 별개다.


![손목을 따라가는 확대 비교](wrist.gif)

위는 직전 C(ecb2bde), 아래는 수정안이다. 캐릭터 오른쪽에서 왼쪽으로 가로베기를 할 때 갈색 장갑의 손바닥 면이 위를 향하고 엄지는 검이 지나온 쪽에 남는다. 17~59번 자세를 초당 18장씩 보여 준다.

![21번 타격과 25번 후속 자세](contact.png)

왼쪽이 이전, 오른쪽이 수정안이다. 첫 줄은 타격, 둘째 줄은 4프레임 뒤다. 검을 거두면서 천천히 손을 돌린다. 검토용 글자는 스프라이트에 포함되지 않는다.

![같은 측면에서 본 전신 비교](before-after.gif)

65개 자세에서 오른손 외 30개 뼈의 변환과 타격 시점은 유지했다. 21~25번 자세에서 손바닥 방향의 수직 성분이 0.99보다 크고, 주먹 중심에서 엄지 패드로 향하는 벡터와 검끝 진행 방향의 내적이 음수인지 검사한다.

[기준 속도 영상 · 60fps](speed.mp4)에서는 검광 없이 4회 재생한다. 자세 65장에 적중 정지 5프레임과 동작 사이 휴식 14프레임을 더했다. GIF는 그 절반 속도다. 운동의 연속성을 다듬은 키프레임 연구로, 관절 토크나 지면 반력을 시뮬레이션한 결과는 아니다.

![가로 베기](orbit.gif)

## 동작 비교

index.html을 내려받아 브라우저에서 연다. 수정 전후, 측면, 위에서 보기, 좌우 반전, 검광, 적중 정지를 선택할 수 있다. C의 실시간 재생은 65프레임 연구용이고 ‘17틱 압축’은 기존 공격 길이로 줄여 보는 기능이다. 기존 A·B와 이전 C는 비교를 위해 타격 시점을 맞춰 재생한다. 게임의 판정, 선입력, 캔슬은 이 자료에 포함하지 않았다.

![위에서부터 A, B, C](compare.gif)

- A는 [PR #23의 첫 타 원화](https://github.com/AimenJoe/fall-city/commit/6fd1fa2ccbc4586285f121238e3a553687d2228e)다.
- B는 발을 딛고 짧게 베는 시안이다.
- C는 더 깊게 몸을 싣고 낮은 자세에서 여유를 두고 검을 거둔다.

## 편집과 검증

Blender 4.3.2에서 Guide.blend는 수정한 C, Planted.blend는 B다. 각 파일에는 Side와 Review 카메라가 있다. C의 타임라인은 1~65이며 타격은 21번 자세다. B는 1~17이며 타격은 4번이다. 적중 정지는 재생기가 추가한다.

- forge.py와 planted.py는 각각 C와 B를 생성한다. 두 스크립트 모두 현재 폴더에 Guide.blend를 저장하므로 별도의 빈 폴더에서 실행한다. 예를 들어 `blender -b --factory-startup -P forge.py -- 0 10 20 27 44 64`로 C의 대표 자세를 그린다.
- `blender -b Guide.blend --python-exit-code 1 -P check_pose.py`로 C의 65개 자세에서 지지점 이동, 하체와 손의 지면 침범, 칼날과 몸의 교차, 최대 전방 도달 시점, 자루 끝과 보호대 중심축 사이 거리, 팔뚝 기준 손의 프레임 간 회전량을 검사한다. 검을 든 손과 팔뚝, 변형되는 목도리는 칼날 교차 검사에서 제외한다.
- cut.png는 6열 3행의 1728×576 투명 시트다. 칸 크기는 288×192, 기준점은 (144, 151)이다. 0부터 세어 0, 9, 17, 20, 22, 24, 27, 30, 33, 36, 39, 42, 45, 49, 54, 59, 64번을 실었다. 마지막 한 칸은 비워 두었다.
