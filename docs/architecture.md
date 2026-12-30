# 구조

```
표(내용) → 월드(규칙) → 사건 → 앱(진행, 소리) → 그리기(읽기만)
```

뒤의 것이 앞의 것을 읽는다. 앞의 것은 뒤의 것을 모른다. nail, knellroot와 같은 방향이다.

| 층 | 어디 | 하는 일 |
|---|---|---|
| 표 | `scene.rs`, `route.rs`의 `Room::spec`, `enemy.rs`의 `Kind::spec`·`Pattern::timing`, `tuning.rs` | 장면, 방, 적, 수치 |
| 규칙 | `world.rs`, `route.rs`, `combat.rs`, `player.rs`, `enemy.rs`, `echo.rs`, `shade.rs`, `collision.rs`, `ground.rs`, `hook/`의 `mod`·`city`·`crumble`·`debris`·`focus`·`foe`·`map`·`shot` | 고정 틱 하나를 계산하고 사건을 낸다 |
| 입력 | `input.rs`, `interface.rs`의 터치 | 장치를 `Actions`로 바꾼다 |
| 앱 | `main.rs`, `save.rs`, `sfx.rs`, `hook/play.rs`, `hook/sound.rs` | 틱을 돌리고, 저장하고, 사건을 듣는다 |
| 그리기 | `view.rs`, `cue.rs`, `art.rs`, `painted/`, `interface.rs`, `hook/draw/` | 월드를 읽어 그린다 |
| 메뉴 | `interface/menu.rs`, `interface/title.rs`, `interface/chime.rs` | 고르기와 그리기, 첫 화면의 장면, 메뉴의 소리 |
| 화면의 자리 | `interface/board.rs`, `interface/signs.rs` | 메뉴와 놀이 중의 글이 어디에 놓이는가. 엔진을 부르지 않아 모든 화면을 시험이 본다 |
| 글 | `words.rs`, `words/ko.rs` | 화면에 나오는 모든 글의 표. 언어마다 하나 |
| 글의 자리 | `text/` | 글의 줄과 칸의 크기를 정한다. 화면도 글꼴도 모르고 글자의 너비를 재는 자만 받는다([0023](decisions/0023-text-layout.md)) |
| 시험용 | `golden.rs`, `telemetry.rs`, `lab.rs` | 규칙 고정, 브라우저 시험, 수치 창 |

## 새것을 더하는 곳

| 더할 것 | 여는 곳 |
|---|---|
| 개발 장면 | `Scene`의 끝에 이름, `Scene::spec`에 한 갈래 |
| 도시의 지형 | `hook/open.txt`의 글자. 벽, 널빤지, 종, 적이 모두 여기에 있다 |
| 방 | `Room`의 끝에 이름, `Room::spec`에 적·발판·거점·문, `save.rs`의 글자, `words/`의 `places`에 지도 이름 |
| 화면의 글 | `words.rs`의 `Words`에 이름, 언어마다의 표에 글. 화면 코드에 글을 바로 적으면 시험이 막는다 |
| 언어 | `words/ko.rs`를 본떠 파일 하나, `words::ALL`에 한 줄, 글꼴([0023](decisions/0023-text-layout.md)) |
| 적 | `Kind`에 이름, `Kind::spec`에 몸과 걸음, `Pattern::timing`에 공격 시간, 그림 |
| 받은 그림 | `tools/painted/pieces.json`과 `prompt/`에 하나, `painted/`에 자세를 고르는 파일 하나. [바꾸는 순서](painted-art.md) |
| 사건 | `world::Event`에 이름. 소리와 번쩍임은 컴파일러가 짚는다 |

## 안전망

- **골든 트레이스** `golden.rs` + `golden.txt`: 장면 12개와 방 6개를 정해 둔 입력으로 10초씩 돌린 기록이다. 구조 작업은 이 파일이 그대로여야 한다. 그리기, 메뉴, 저장은 보지 않는다.
- **읽기만 하는 앱**: `hook/play.rs`는 월드를 `&World`로 받는다. 앱이 월드에 돌려주는 것은 잔상이 나를 모습(`echo.paint`) 하나이고 규칙은 그것을 읽지 않는다. #49에서 적을 맞힌 뒤 게임이 4분의 1 속도로 느려진 고장은 앱이 월드에 되쓰던 값 때문이었다.
- **표 시험**: 장면 번호가 움직이지 않는지, 모든 방에 닿는지, 내리는 자리가 문턱에 걸리지 않는지 본다.
- **층 시험** `tests/test_layers.py`: 규칙 코드가 화면, 소리, 키보드를 부르면 실패한다.
- **브라우저 시험** `tests/desktop.py`, `tests/release.py`, `tests/pwa.py`: 실제 빌드를 조작한다. `tests/release.py`는 메뉴의 칸을 좌표가 아니라 게임이 알려 주는 이름(`window.fallCityRows`)으로 누른다.

## 구조 작업

한 줄이 PR 하나다. 동작을 바꾸지 않는다.

| | 할 일 | 상태 |
|---|---|---|
| S1 | 골든 트레이스 | 끝 |
| S2 | 장면, 방, 적을 표로 | 끝 |
| S3 | `main.rs`를 진행, 그리기, 소리, 시험용 상태로 나누기 | 끝 |
| S4 | 비교용 스위치 지우기(이동 A/B, 전투 A/B, 추가 효과). 플레이어에게 보이는 규칙은 기본값 그대로다 | 끝 |
| S5 | 두 몸(`Player`와 `Hero`, `Enemy`와 `Foe`) | 끝: 합치지 않는다. 규칙의 몸은 `Player`와 `Enemy`이고, `Hero`와 `Foe`는 틱 끝에 그것을 옮겨 적은 보기 값이다(`Stage::dress`, `Foe::dress`). 거꾸로 가는 것은 갈고리가 몸에 주는 속도와 보는 쪽(`World::tether`)뿐이다. 어긋남은 두 벌이어서가 아니라 양쪽에서 써서 생겼고, 그리기의 200곳 넘는 자리를 고칠 값은 없다 |
| S6 | 앱은 월드를 읽기만 | 끝. `world::Event`와 `hook::Event`는 합치지 않는다. 앞은 화면과 안내음이, 뒤는 자리가 있는 이펙트가 듣는다 |
| S7 | 지형 하나로 | 규칙은 끝: 몸과 적과 탄은 `Ground`에게 묻고, 도시(`Room::City`)는 칸 지도가 곧 땅이다. 한 화면 방 여섯의 문, 발판, 그림에 남은 숫자는 방을 도시로 옮기며 걷는다. 따로 일을 만들지 않는다 |
| S8 | 시험만 쓰는 필드(`#[cfg(test)]`)와 옛 지형 걷기 | 갈고리 회귀 시험이 `open.txt`에서 돌면 `level.txt`, `fixture.rs`와 함께 지운다 |
| S9 | `interface.rs`(1,300줄)에서 터치와 화면 표시를 나누기. 메뉴(0013)와 글(0023)은 나눴다 | 0.3의 중앙역이 합쳐진 뒤 |
| S10 | `hook/draw.rs` 나누기 | 끝: 사건 `feel`, 칸과 적 `ground`, 겨눔과 줄 `sight`, 자세 `body`, 베는 빛 `light` |

남은 S7~S9는 콘텐츠를 막지 않는다. 구역을 만들며 닿는 곳부터 한다.

하지 않는 것: ECS, 플러그인, 스크립트 언어, 방 편집기. 필요한 것은 한 방향으로 흐르는 상태와 칸 지도이지 틀이 아니다.
