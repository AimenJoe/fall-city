# 0020 · 개발판을 APK 두 가지로 올린다

2026-12-29. AimenJoe의 말은 "다른게임들 어떻꼐 pre release 버전 배포하는지 참조해서 개발 버전 APK 로도 배포해, 네이티브 버전과 웹뷰 버전. Pwa 설정 바꿔야 할것 있으면 바꿔주고"다. Naïl의 결정 0286, 0376과 Knellroot의 개발판을 옮겨 왔다.

## 두 앱

| | 네이티브 | 웹뷰 |
|---|---|---|
| 파일 | `fall-city-dev.apk` | `fall-city-dev-web.apk` |
| 이름 | Fall City dev | Fall City dev (web) |
| 패키지 | `io.github.aimenjoe.dev.fall_city` | `io.github.aimenjoe.dev.fallcityweb` |
| 게임 | 앱 안에 들어 있다 | 켤 때 [개발판 웹](https://dev--fall-city.netlify.app/)에서 받는다 |
| 새 판 | 다시 받아 깐다 | 다시 켠다 |
| 다시 만드는 때 | release 갈래의 게임이 바뀔 때 | 껍데기(`android-web/`)가 바뀔 때 |

둘 다 미리 보기 릴리스 [`dev`](https://github.com/AimenJoe/fall-city/releases/tag/dev) 하나에 갈아 끼운다. 정식판, 홈 화면 앱과 나란히 깔리고 저장도 따로다. 정식 APK는 전처럼 `native.yml`이 만들며 바뀐 것이 없다.

## 정한 것

- **켜 본 것만 올린다.** 빌드와 서명 검사를 다 지난 앱도 켜자마자 죽을 수 있다. Naïl과 Knellroot의 첫 개발판이 그랬다. `tools/android/smoke.mjs`가 에뮬레이터에 깔아 시작, 뒤로, 내려갔다 돌아오기, 저장을 해 보고, 지나야 올린다. 두 게임은 올린 뒤에 시험한다.
- **패키지 이름은 `fall_city`로 끝난다.** cargo-quad-apk가 마지막 조각을 라이브러리 이름으로 쓴다.
- **웹뷰 앱은 웹이 못 하는 것만 맡는다.** 패드, 뒤로 가기, 가로 전체 화면이다. Android WebView는 패드를 Gamepad API로 넘기지 않아 앱이 읽고 `web/shell.js`가 표준 패드로 바꿔 준다. 브라우저에서는 이 파일이 아무 일도 하지 않는다.
- **뒤로 가기는 게임의 Esc다.** 앱은 홈이나 최근 앱에서 닫는다.
- **시험은 이 커밋의 웹으로 한다.** 개발판 웹은 합친 뒤에야 바뀐다. 시험용 앱은 러너의 웹을 열고, 올릴 앱은 켜지는지만 따로 본다.
- **정식판의 바뀐 목록은 앞의 정식판부터 센다.** `release.yml`에 시작 태그를 적어 `dev` 태그가 끼지 않게 했다.
