#!/usr/bin/env bash
# 네이티브 APK를 묶는 cargo-quad-apk를 깐다. 정식판(native.yml)과 개발판(android-dev.yml)이 함께 쓴다.
# 원본은 매니페스트의 configChanges를 셋으로 굳혀 두어, 켜 둔 채 어두운 테마나 글자 크기가 바뀌면 Android가 화면을 다시 만들고
# miniquad는 두 번 시작하지 못해 앱이 꺼진다. Cargo.toml로는 바꿀 수 없어 그 한 줄만 고쳐 빌드한다. docs/decisions/0020-dev-apks.md
set -euo pipefail
rev=d411c8fe1c08339e46d7dc6b40ac04ea5e3a01b6
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git -C "$work" init -q
git -C "$work" fetch -q --depth 1 https://github.com/not-fl3/cargo-quad-apk "$rev"
git -C "$work" checkout -q FETCH_HEAD
python3 - "$work/src/ops/build.rs" <<'PY'
import sys
from pathlib import Path
file = Path(sys.argv[1])
text = file.read_text()
old = 'android:configChanges="orientation|keyboardHidden|screenSize"'
new = ('android:configChanges="mcc|mnc|locale|layoutDirection|touchscreen|keyboard|keyboardHidden|navigation|orientation|screenLayout|screenSize|smallestScreenSize|uiMode|density|fontScale|fontWeightAdjustment|colorMode|grammaticalGender|assetsPaths"')
assert text.count(old) == 1
file.write_text(text.replace(old, new))
PY
cargo install --locked --path "$work"
