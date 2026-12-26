# 빌드와 배포

Rust는 rust-toolchain.toml에 고정한다. Linux는 libasound2-dev, libudev-dev, pkg-config, Python 3.11 이상과 Node가 필요하다. cargo run으로 기본 개발판을 실행한다. bash tools/check.sh는 두 설정의 fmt, 테스트, Clippy, WASM 조립과 라이선스 동봉을 검사하고 out에 두 ZIP과 독립 HTML을 쓴다. 마지막 dist는 개발판이다.

- release/v0.1 및 PR은 개발판과 운영판을 빌드해 각각 검사한다. 개발판은 python3 tests/desktop.py 및 python3 -m http.server 8382 --directory dist 실행 후 python3 tests/mobile.py, WebKit은 webkit 인자를 쓴다. Python Playwright와 chromium이 필요하다.
- 운영판 ZIP을 빈 out/worker로 풀고 python3 -m http.server 8389 --directory out/worker 실행 후 python3 tests/release.py http://127.0.0.1:8389/ 로 실제 터치 경로를 검사한다.
- 개발 웹은 확인된 fall-city Netlify에 dev ZIP 내용만 배포한다. 운영판은 새 전용 Cloudflare Worker web-game-fall-city에 wrangler deploy로 올린다. 다른 게임과 도메인 설정은 공유하지 않는다. 운영 배포 전에 계정과 동일 이름의 기존 리소스 유무를 확인한다.
- main 반영과 태그는 검토 후 진행한다. Cargo.toml 버전과 docs/releases/v버전.md가 일치해야 한다. 호스팅 자격 증명을 저장소나 빌드 아티팩트에 포함하지 않는다.

## 네이티브
Native 워크플로는 release/** 및 main push, 수동 실행에서 운영 설정을 빌드한다. Windows zip, macOS universal app zip, Linux tar.gz, Android 테스트 APK와 iOS 미서명 IPA를 별도 Actions 아티팩트로 받는다. 배포용 인증서·스토어 업로드는 사용하지 않는다. APK 테스트 서명은 러너에 따라 달라질 수 있다.

## fallcity.beardworks.io

- GitHub Pages는 gh-pages 브랜치 루트를 게시한다. 홈페이지 수정 시 site/ 내용과 assets/descent.png, assets/type/serif.ttf, assets/type/gowunbatang-OFL.txt를 루트에 동기화한다. CNAME과 .nojekyll은 유지한다. 한국어는 /, 영어는 /en/에 있다.
- Cloudflare에서 프록시된 CNAME은 aimenjoe.github.io를 가리킨다. /play 및 /play/*만 web-game-fall-city에서 처리한다. 운영 ZIP을 풀어 배포하고 play/ 디렉터리 구조를 보존한다. 개발판과 독립 HTML은 이 경로를 사용하지 않는다.
- 배포 후 python3 tests/release.py https://fallcity.beardworks.io/ 로 홈페이지부터 게임까지 확인한다.

## Web 배포 승인

PR은 검사만 실행한다. 배포 환경의 유일한 Required reviewer는 AimenJoe이며 관리자 우회는 끈다. 직접 시작한 실행도 승인할 수 있게 Prevent self-review는 끈다. 두 환경 모두 이 조건이 충족되기 전에는 배포를 건너뛴다. 설정 후에는 Actions → Web → Review deployments에서 대상 환경과 커밋을 확인하고 직접 승인한다. 배포 직전 같은 실행과 환경의 승인 기록을 다시 확인한다.  release/** 또는 main push와 해당 브랜치 수동 실행에서 Web의 check가 통과하면 같은 실행의 ZIP을 새 러너에 내려받는다. 이전 커밋 재실행은 브랜치 최신 SHA가 다르면 중단한다. Native와 Pages는 별개다.

GitHub Settings → Environments에서 다음 환경별로 배포 브랜치를 제한하고 환경 시크릿을 등록한다.

- web-development (release/**) — NETLIFY_AUTH_TOKEN. 기존 fall-city 사이트의 dev--fall-city.netlify.app을 먼저 검증한 뒤 fall-city.netlify.app에도 같은 개발판을 게시한다.
- web-production (main) — CLOUDFLARE_ACCOUNT_ID, CLOUDFLARE_API_TOKEN (해당 계정 Workers Scripts 편집). 기존 Worker와 /play 경로만 사용한다.

인증이 없거나 HTTPS로 받은 touch.js 및 game.wasm이 ZIP과 다르면 deploy가 실패한다. 원인 해결 후 최신 실행에서 실패한 작업을 다시 실행한다. 이미 게시된 파일이 자동으로 롤백되지는 않는다.


### 관리자 최초 설정

- 저장소 루트에서 소유자 권한의 GitHub CLI로 `python3 tools/configure_approvals.py --apply`를 한 번 실행한다. 기존에 다른 보호 설정이나 같은 이름의 Ruleset이 있으면 덮어쓰지 않는다. 시크릿은 읽거나 변경하지 않는다.
- Settings → Environments에서 두 환경 모두 Allow administrators to bypass configured protection rules를 끄고 저장한다. 검증은 `python3 tools/configure_approvals.py`로 한다.
- 수동 설정도 가능하다. 두 환경의 Required reviewers와 Selected branches는 위 표기대로 설정한다. Settings → Rules → Rulesets → Import a ruleset에서 `.github/rulesets/main.json`과 `release.json`을 각각 가져와 Active 상태로 둔다. main에는 PR과 GitHub Actions의 check가 필요하다. release/** 생성·수정·삭제·강제 푸시는 기존 두 게임과 동일한 관리자와 앱 예외 목록을 따른다. 이 예외는 배포 승인 권한을 주지 않는다.
- 배포 시크릿을 해당 환경에만 보관한다. 기존 커밋을 재실행하면 그 시점의 워크플로를 사용하므로 GitHub 환경 보호를 반드시 적용한다. 보호가 완료되기 전에는 이전 실행을 재시도하지 않는다.
