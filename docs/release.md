# 빌드와 배포

Rust는 rust-toolchain.toml에 고정한다. Linux는 libasound2-dev, libudev-dev, pkg-config, Python 3.11 이상과 Node가 필요하다. cargo run으로 기본 개발판을 실행한다. bash tools/check.sh는 두 설정의 fmt, 테스트, Clippy, WASM 조립과 라이선스 동봉을 검사하고 out에 두 ZIP과 독립 HTML을 쓴다. 마지막 dist는 개발판이다.

- release/v0.1 및 PR은 개발판과 운영판을 빌드해 각각 검사한다. 개발판은 python3 tests/desktop.py 및 python3 -m http.server 8382 --directory dist 실행 후 python3 tests/mobile.py, WebKit은 webkit 인자를 쓴다. Python Playwright와 chromium이 필요하다.
- 운영판 ZIP을 빈 out/worker로 풀고 python3 -m http.server 8389 --directory out/worker 실행 후 python3 tests/release.py http://127.0.0.1:8389/ 로 실제 터치 경로를 검사한다.
- 로딩 화면, 설치 정보, 오프라인 실행은 python3 tests/pwa.py out/해당판.zip으로 검사한다. 아이콘과 로딩 그림은 python3 tools/icons/make_icons.py(Pillow 필요)로 다시 그려 커밋한다.
- 개발 웹은 확인된 fall-city Netlify에 dev ZIP 내용만 배포한다. 운영판은 새 전용 Cloudflare Worker web-game-fall-city에 wrangler deploy로 올린다. 다른 게임과 도메인 설정은 공유하지 않는다. 운영 배포 전에 계정과 동일 이름의 기존 리소스 유무를 확인한다.
- main 반영은 검토 후 진행한다. 태그와 GitHub Release는 아래 「버전 올리기 = 릴리스」가 만든다. 호스팅 자격 증명을 저장소나 빌드 아티팩트에 포함하지 않는다.

## 네이티브
Native 워크플로는 release/** push와 수동 실행에서 운영 설정을 빌드한다. Windows zip, macOS universal app zip, Linux tar.gz, Android 테스트 APK와 iOS 미서명 IPA를 별도 Actions 아티팩트로 받고, Release에 붙일 모습 그대로 모은 것을 release-files로 받는다. main에서는 새 버전일 때만 Release 워크플로가 Native를 부른다. 배포용 인증서·스토어 업로드는 사용하지 않는다.

APK는 저장소 시크릿 ANDROID_DEBUG_KEYSTORE_B64의 디버그 키로 서명한다. 시크릿이 없으면 빌드마다 키가 달라져 이전 앱을 지워야 설치된다. 한 번만 만들고 바꾸지 않는다. 키는 GitHub의 러너 안에서 만들어져 시크릿에 바로 들어가므로 컴퓨터가 없어도 된다. 시크릿은 다시 꺼내 볼 수 없으니 지우지 않는다.

1. GitHub → Settings → Developer settings → Fine-grained tokens에서 이 저장소 하나에 Secrets: Read and write만 주는 토큰을 짧은 기한으로 만든다.
2. 저장소의 Settings → Secrets and variables → Actions에 SECRETS_TOKEN이라는 이름으로 넣는다.
3. signing-key.yml을 넣는 PR을 합친다. Signing key가 한 번 돌고 요약에 "넣었다"가 나온다. 시크릿이 이미 있으면 덮어쓰지 않고 끝난다. 토큰보다 먼저 합치면 아무 일도 하지 않는다. 시크릿은 실행이 줄에 설 때 읽히므로 그 실행을 다시 돌리는 데 기대지 않는다.
4. SECRETS_TOKEN 시크릿과 그 토큰을 지운다.
5. signing-key.yml과 이 순서를 지우는 PR에서 android-dev.yml과 android-web.yml도 함께 고친다. 합치면 두 앱의 새 실행이 생겨 개발판 APK 둘이 새 키로 다시 올라간다. 키를 넣기 전에 깐 앱은 한 번 지우고 깔며, 그 뒤로는 덮어 깐다.

## 개발판 APK

폰에서 받는 주소는 바뀌지 않는다. 까닭은 [결정 0020](decisions/0020-dev-apks.md)에 있다.

- 네이티브: https://github.com/AimenJoe/fall-city/releases/download/dev/fall-city-dev.apk
- 웹뷰: https://github.com/AimenJoe/fall-city/releases/download/dev/fall-city-dev-web.apk

Android dev 워크플로가 release 갈래에서 게임이 바뀔 때 네이티브 앱을, Android web이 `android-web/`나 아이콘이 바뀔 때 웹뷰 앱을 만든다. 둘 다 에뮬레이터에서 해 보는 `tools/android/smoke.mjs`를 지나야 미리 보기 릴리스 `dev`에 올라간다. 앱을 만드는 길을 고친 PR에서는 시험만 하고 올리지 않는다. 다시 올리려면 Actions에서 그 워크플로의 마지막 실행을 Re-run all jobs로 돌린다. 워크플로가 main에도 들어간 뒤에는 Run workflow로 release 갈래를 골라 돌릴 수도 있다. 시험한 화면은 실행의 android-dev-shots, android-web-shots 아티팩트에 남는다. 아이콘은 `python3 tools/icons/make_icons.py android`로 다시 그린다.

## 버전 올리기 = 릴리스

1. release 갈래에서 Cargo.toml의 version과 version_code를 올리고 docs/releases/v버전.md를 쓴다. 이 파일이 Release 본문이 된다.
2. release/** → main PR을 열고 check가 통과하면 AimenJoe가 Merge한다.
3. Release 워크플로가 main의 버전을 읽는다. 태그가 아직 없고 본문이 있으면 태그 v버전을 만들고, Native로 앱을 빌드해 GitHub Release에 붙인다. 태그가 이미 있거나 본문이 없으면 아무것도 하지 않는다.
4. 운영 웹은 따로 Actions → Web → Review deployments에서 승인한다.

붙는 파일은 FallCity-Windows.zip, FallCity-macOS.zip, FallCity-Linux.tar.gz, FallCity-Android.apk, FallCity-Android-licenses.zip, FallCity-unsigned.ipa다. 빌드가 일시적으로 실패하면 같은 실행에서 실패한 작업만 다시 돌린다. 코드를 고쳐야 하면 태그가 이미 있으므로 버전을 다시 올린다. 잘못 낸 버전은 Actions → Release → Run workflow의 drop에 태그를 적어 거둔다.

## fallcity.beardworks.io

- GitHub Pages는 gh-pages 브랜치 루트를 게시한다. 홈페이지 수정 시 site/ 내용과 assets/descent.png, assets/type/serif.ttf, assets/type/gowunbatang-OFL.txt를 루트에 동기화한다. CNAME과 .nojekyll은 유지한다. 한국어는 /, 영어는 /en/에 있다.
- Cloudflare에서 프록시된 CNAME은 aimenjoe.github.io를 가리킨다. /play 및 /play/*만 web-game-fall-city에서 처리한다. 운영 ZIP을 풀어 배포하고 play/ 디렉터리 구조를 보존한다. 개발판과 독립 HTML은 이 경로를 사용하지 않는다.
- 배포 후 python3 tests/release.py https://fallcity.beardworks.io/ 로 홈페이지부터 게임까지 확인한다.

## Web 배포 승인

PR은 검사만 실행한다. 개발판(web-development)은 release/** push의 check가 통과하면 승인 없이 바로 올라간다. 환경의 갈래 제한은 그대로 둔다.

운영판(web-production)의 유일한 Required reviewer는 AimenJoe이며 관리자 우회는 끈다. 직접 시작한 실행도 승인할 수 있게 Prevent self-review는 끈다. 이 조건이 충족되기 전에는 운영 배포를 건너뛴다. Actions → Web → Review deployments에서 대상 환경과 커밋을 확인하고 직접 승인한다. 배포 직전 같은 실행과 환경의 승인 기록을 다시 확인한다.

release/** 또는 main push와 해당 브랜치 수동 실행에서 Web의 check가 통과하면 같은 실행의 ZIP을 새 러너에 내려받는다. 이전 커밋 재실행은 브랜치 최신 SHA가 다르면 중단한다. Native와 Pages는 별개다.

GitHub Settings → Environments에서 다음 환경별로 배포 브랜치를 제한하고 환경 시크릿을 등록한다.

- web-development (release/**) — NETLIFY_AUTH_TOKEN. 기존 fall-city 사이트의 dev--fall-city.netlify.app을 먼저 검증한 뒤 fall-city.netlify.app에도 같은 개발판을 게시한다.
- web-production (main) — CLOUDFLARE_ACCOUNT_ID, CLOUDFLARE_API_TOKEN (해당 계정 Workers Scripts 편집). 기존 Worker와 /play 경로만 사용한다.

인증이 없거나 HTTPS로 받은 JS, game.wasm, 매니페스트, 아이콘이 ZIP과 다르면 deploy가 실패한다. 원인 해결 후 최신 실행에서 실패한 작업을 다시 실행한다. 이미 게시된 파일이 자동으로 롤백되지는 않는다.


### 관리자 최초 설정

- 저장소 루트에서 소유자 권한의 GitHub CLI로 `python3 tools/configure_approvals.py --apply`를 한 번 실행한다. 기존에 다른 보호 설정이나 같은 이름의 Ruleset이 있으면 덮어쓰지 않는다. 시크릿은 읽거나 변경하지 않는다.
- Settings → Environments → web-development에서 Required reviewers를 끄고 저장한다. 켜져 있으면 개발판도 매번 승인을 기다린다.
- Settings → Environments → web-production에서 Allow administrators to bypass configured protection rules를 끄고 저장한다. 검증은 `python3 tools/configure_approvals.py`로 한다.
- 수동 설정도 가능하다. Required reviewers는 web-production에만, Selected branches는 두 환경 모두 위 표기대로 설정한다. Settings → Rules → Rulesets → Import a ruleset에서 `.github/rulesets/main.json`과 `release.json`을 각각 가져와 Active 상태로 둔다. main에는 PR과 GitHub Actions의 check가 필요하다. release/** 생성·수정·삭제·강제 푸시는 기존 두 게임과 동일한 관리자와 앱 예외 목록을 따른다. 이 예외는 배포 승인 권한을 주지 않는다.
- 배포 시크릿을 해당 환경에만 보관한다. 기존 커밋을 재실행하면 그 시점의 워크플로를 사용하므로 GitHub 환경 보호를 반드시 적용한다. 보호가 완료되기 전에는 이전 실행을 재시도하지 않는다.
