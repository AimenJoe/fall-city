# 추락하는 도시 · 작업 규칙

Rust + macroquad로 만드는 2D 액션 탐험 게임. 웹이 먼저고 폰 터치, 키보드, 패드를 함께 지원한다.

## 먼저 읽을 것

1. [docs/plan.md](docs/plan.md) — 지금 어느 단계이고, 무엇을 남기고 버리며, 사람이 할 일이 무엇인가
2. [docs/process.md](docs/process.md) — 일 하나가 지나는 절차와 누가 무엇을 정하는가
3. [docs/architecture.md](docs/architecture.md) — 코드의 층, 새 내용을 더하는 곳, 남은 구조 작업
4. [docs/decisions/](docs/decisions/) — 왜 그렇게 정했는가. 바꿀 때는 새 번호로 적는다

빌드와 배포는 [docs/release.md](docs/release.md), 일반 지식은 github.com/AimenJoe/KB의 `maps/gamedev.md`에서 찾는다. 프로젝트 기록은 이 레포에, 프로젝트가 사라져도 쓸 지식은 KB에 둔다.

## 지키는 것

- 규칙은 60Hz 고정 틱에서만 돈다. 규칙 코드는 화면, 소리, 키보드를 모른다(`tests/test_layers.py`).
- 새 장면, 방, 적은 표 한 갈래로 더한다. 내용 enum을 고르는 곳에 `_ =>`를 새로 쓰지 않는다.
- 손맛 수치는 `src/tuning.rs`에, 적의 수치는 `src/enemy.rs`의 표에 둔다.
- 저장 키, 장면 번호, 방 글자의 뜻은 바꾸지 않는다. 더하기만 한다.
- 구조를 바꾸는 커밋과 동작을 바꾸는 커밋을 섞지 않는다. 구조 커밋에서는 `src/golden.txt`가 바뀌지 않는다.
- 동작을 일부러 바꿨으면 `GOLDEN_WRITE=1 cargo test golden`으로 다시 쓰고, 바뀐 까닭을 커밋에 적는다.
- 생성된 그림과 표(`cel_map.rs`, `sheet.rs`, PNG)는 손으로 고치지 않는다. `tools/`의 원본을 고쳐 다시 만든다.
- 화면에 새 글자를 쓰면 `python3 tests/test_glyphs.py`로 글꼴에 있는지 본다.

## 커밋 전

`bash tools/check.sh`. 화면이나 조작을 고쳤으면 `tests/desktop.py`와 `tests/release.py`도 돌린다. 돌리지 못한 것은 보고에 적는다.

## 하지 않는 것

- 지금 단계의 통과 기준 밖에 있는 콘텐츠를 먼저 쌓지 않는다.
- main에 바로 push하지 않는다. 버전 올리기, 운영 배포, 상점, 돈, 계정은 AimenJoe가 정한다.
- 라이선스를 확인하지 않은 에셋과 비밀 값을 커밋하지 않는다. 이 레포는 공개다.
- 커밋 메시지, PR 본문, 주석에 AI 도구 표시나 모델 이름을 남기지 않는다.
- 커밋 작성자는 세션의 기본 git 계정 그대로 둔다. 바꾸면 서명이 맞지 않는다. 스쿼시로 합치면 AimenJoe의 커밋이 된다.
- 대화, 문서, 커밋은 한국어로, 코드 식별자는 영어로 쓴다.
