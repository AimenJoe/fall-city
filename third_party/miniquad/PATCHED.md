# miniquad 0.4.11 — nail-under-the-roots 패치본(Knellroot가 그대로 가져옴, 0022)

crates.io `miniquad 0.4.11` 원본(MIT OR Apache-2.0, 라이선스 파일 그대로)에서 아래를 고쳤다(docs/decisions/0075·0143).

- `src/native/android/keycodes.rs`: Android 게임패드 버튼 키코드(KEYCODE_BUTTON_A 96 … BUTTON_MODE 110)를
  `KeyCode::F13`~`F25`로 넘긴다. 원본은 이 키코드들을 `Unknown`으로 버려서, Android에서 D패드(화살표 키로 들어온다)
  말고는 패드 버튼이 하나도 들어오지 않았다.

루트 `Cargo.toml`의 `[patch.crates-io]`가 이 폴더를 쓴다. cargo-quad-apk도 `java/MainActivity.java`를 이 폴더에서 가져간다.
miniquad를 올릴 때는 새 원본을 받아 같은 패치를 다시 넣는다(`git diff`로 이 파일의 변경을 본다).
- `src/lib.rs` 맨 위 `#![allow(warnings)]`: 경로 의존성은 cargo가 경고를 숨기지 않아(crates.io 의존성은 `--cap-lints`로 숨긴다) 원본의 dead_code 경고가 우리 빌드·clippy 출력에 섞였다.
- 패드 축(0143): `java/MainActivity.java` `QuadSurface.onGenericMotionEvent`(조이스틱 축 여섯을 넘기고 true, import `InputDevice`),
  `java/QuadNative.java` `surfaceOnJoystick`, `src/native/android.rs`의 JNI 진입점 `surfaceOnJoystick` + `pub fn joystick_axes()`.
  cargo-quad-apk는 `QuadNative.java`도 이 폴더에서 가져간다(build.rs의 `miniquad_root_path.join("java")`).
- 키 반복(0171): 원본은 Android가 버튼을 누르고 있는 동안 보내는 반복 `ACTION_DOWN`(`getRepeatCount() > 0`)을 전부 새 누름으로
  넘겨(`key_down_event(…, false)`) macroquad의 `is_key_pressed`가 누르고 있는 내내 다시 참이 됐다 — 땅파기·강타 모으기가 안 됐다.
  `java/MainActivity.java` `onKey`가 `surfaceOnKeyDown(keyCode, repeat)`로 플래그를 넘기고, `QuadNative.java`·`src/native/android.rs`
  (`Message::KeyDown { repeat }`)가 `key_down_event`까지 전한다. 웹(`event.repeat`)·데스크톱과 같아졌다.
- 몰입 모드(Knellroot 0046): `java/MainActivity.java` `setFullScreen` — API 30+에서 원본은 `setDecorFitsSystemWindows(false)`만 해서
  바가 숨지 않고 내용이 바 밑까지 그려질 뿐이었다. `getInsetsController()`로 상태·내비게이션 바를 `hide`하고
  `BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE`(쓸면 잠깐 보였다 다시 숨음), 끌 때는 `show`. import `WindowInsetsController`.
- iOS 게임 컨트롤러(Knellroot 0137): 원본 iOS 백엔드는 패드를 읽지 않는다(gilrs에도 iOS가 없다). 새 파일 `src/native/ios_pad.rs`가
  Apple GameController(`GCController.controllers` → 첫 `extendedGamepad`)를 그리기마다 읽어 버튼 열둘을 Android 패치와 같은
  `KeyCode::F13`~`F24` 눌림·뗌 이벤트로, 스틱·D패드를 `joystick_axes()`(Android와 같은 배열·같은 부호, 아래가 +y)로 넘긴다.
  `src/native/ios.rs` `draw_in_rect`가 `update()` 직전에 `ios_pad::poll`을 부르고, `src/native.rs`가 iOS에서 `joystick_axes`를 내보낸다.
  GameController 프레임워크는 `ios_pad.rs`의 `#[link]` + 알림 상수 참조로 잇는다(링크가 빠지면 panic하지 않고 "패드 없음" — `Class::get`).
  연결·끊김 알림 구독·`autoreleasepool`·패드 여럿 합치기는 nail 0288과 견주어 더했다(0137 손질).
- 화면 밀도(Knellroot 0252, 2026-11-19): 원본 Android 백엔드는 dpi_scale을 늘 1로 둔다. `java/MainActivity.java` `onCreate`가
  `QuadNative.activityOnDensity(getResources().getDisplayMetrics().density)`, `java/QuadNative.java`·`src/native/android.rs`의 JNI 진입점
  `activityOnDensity` + `pub fn display_density()`(못 받았으면 0). 게임은 `screen::dp()`로 읽는다.
- 창이 보이지 않나(Knellroot 0294, 2026-12-01): 원본은 최소화 · 포커스 잃음 · (macOS) 창 옮김을 모두 같은 `window_minimized_event`로 내서
  보이는데 포커스만 잃은 창과 숨은 창을 가를 수 없었다. 사건은 그대로 두고, 새 물음 `window::hidden()`(`src/lib.rs`)이 백엔드가 적는
  `native::HIDDEN`(`src/native.rs` `set_hidden`)을 읽는다 — Windows `WM_SIZE`의 SIZE_MINIMIZED(`windows.rs`), macOS
  `windowDidChangeOcclusionState`의 `occlusionState`(`macos.rs` — 원본의 60 fps 잠은 그대로, 게임이 더 길게 쉬면 저절로 0),
  X11 UnmapNotify · MapNotify · PropertyNotify `_NET_WM_STATE`의 `_NET_WM_STATE_HIDDEN` · VisibilityNotify FullyObscured
  (`linux_x11.rs` 끝의 `hide` — 셋 중 하나라도), Android 표면 없음(`android.rs`). 웹 · iOS · Wayland는 늘 false.
  Android 고리(`android.rs`)는 표면이 없는 동안 `update` + `yield_now`로 빈 고리를 쉬지 않고 돌던 것을 사건을 100ms까지 기다리게 했다.
- 안전 영역(Knellroot 0373, 2026-12-11 — nail-under-the-roots 0325의 꼴): Android `java/MainActivity.java` `onApplyWindowInsets`가
  `WindowInsets.Type.displayCutout()`에서 시스템 막대 여백을 뺀 기기 px를 `QuadNative.surfaceOnSafeInsets`로 넘기고, `src/native/android.rs`가
  받아 `pub fn safe_insets()`. iOS `src/native/ios.rs`의 `pub fn safe_insets()`가 키 창의 `safeAreaInsets`(포인트)를 읽고
  `src/native.rs`가 `ios_safe_insets`로 내보낸다. 게임은 `screen::safe_insets()`로 읽는다.
- Android 16 뒤로(Knellroot 0375, 2026-12-11 — nail-under-the-roots 0389의 꼴): targetSdk 36 앱은 Android 16에서 뒤로를 KEYCODE_BACK이
  아니라 `OnBackInvokedCallback`으로만 받는다(없으면 시스템이 앱을 닫는다). `java/MainActivity.java` `onCreate`가 API 33+에서 콜백을 걸고,
  콜백은 `QuadNative.surfaceOnKeyDown/Up(KEYCODE_BACK)`을 60ms 사이로 부른다. 13~15는 매니페스트 플래그가 없어 예전처럼 키로 온다.
- 내려갈 때의 사건(Knellroot 0374, 2026-12-11 — nail-under-the-roots 0389의 꼴): 원본 iOS는 비활성(Pause)에 고리만 멈춰
  `window_minimized_event`가 오지 않았다. `src/native/ios.rs`의 첫 Pause는 사건을 넘기고 두 프레임 더 그린 뒤(`pause_frames`) 멈추고,
  다시 온 Pause(`applicationDidEnterBackground:`)는 곧바로 멈춘다. Resume은 `window_restored_event`를 넘긴다.
  웹 `src/native/wasm.rs` `focus(false)`는 최소화 사건 뒤 그 자리에서 `update` + `draw`를 한 번 돈다 — 숨은 탭은 requestAnimationFrame이
  오지 않아 앱이 사건을 돌아올 때까지 읽지 못했다.
- 120Hz 폰의 60 fps(Knellroot 0378, 2026-12-11): `java/MainActivity.java` `surfaceCreated`가 Android 11+에서
  `surface.setFrameRate(60f, FRAME_RATE_COMPATIBILITY_DEFAULT)`로 60을 바란다고 알린다(nail 0389와 같음 — 힌트라 120에 남을 수 있다).
  iOS는 손대지 않았다 — iPhone은 `CADisableMinimumFrameDurationOnPhone`을 켜지 않은 앱을 60에 묶는다(`ios/Info.plist`에 없다).
- 진동(Knellroot 0379, 2026-12-11): 원본에는 진동이 없다. Android — `java/MainActivity.java` `vibrate(int ms, int amp)`(API 31+
  `VibratorManager`, 그 아래 `VIBRATOR_SERVICE`, `VibrationEffect.createOneShot`, 세기를 못 고르는 기기는 기본 세기, ms 1..500)와
  `src/native/android.rs` `pub fn vibrate(ms, amp)`(JNI `call_void_method`). 매니페스트 권한 `VIBRATE`는 게임의 `Cargo.toml`이 붙인다.
  iOS — `src/native/ios.rs` `pub fn impact(heavy)`(`UIImpactFeedbackGenerator` heavy = 2 · light = 0, 만들고 한 번 울리고 놓는다 — 주 스레드에서 부른다).
- 지운 그림 판 잊기(Fall City, 2026-12-29): 원본 `delete_texture`는 GL에서 판을 지우면서도 묶음 기록(`cache.textures`)에는 남겨 두어,
  다음 `new_texture` · `texture_update`가 끝날 때 지운 판을 다시 묶었다(웹 콘솔의 `glBindTexture called with an already deleted texture`).
  `src/graphics/gl/cache.rs` `forget_texture`가 그 기록을 지우고, `src/graphics/gl.rs` `delete_texture`가 부른다.
