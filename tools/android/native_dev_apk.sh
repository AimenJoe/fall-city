#!/usr/bin/env bash
# 네이티브 개발판 APK. 운영 앱 곁에 따로 깔리도록 이름을 바꿔 빌드하고 검사한다. docs/decisions/0020-dev-apks.md
#   bash tools/android/native_dev_apk.sh 나갈.apk
set -euo pipefail
out=$(realpath -m "$1")
cd "$(dirname "$0")/../.."
keep=$(mktemp)
cp Cargo.toml "$keep"
trap 'cp "$keep" Cargo.toml; rm "$keep"' EXIT
# cargo-quad-apk는 패키지 이름의 마지막 조각을 라이브러리 이름으로 쓴다. fall_city로 끝나지 않으면 켜자마자 죽는다.
python3 - "$(git rev-parse --short=7 HEAD)" <<'PY'
import sys, tomllib
from pathlib import Path
file = Path('Cargo.toml')
text = file.read_text()
version = tomllib.loads(text)['package']['version']
for old, new in (
    ('package_name = "io.github.aimenjoe.fall_city"', 'package_name = "io.github.aimenjoe.dev.fall_city"'),
    ('\nlabel = "Fall City"\n', '\nlabel = "Dev Fall City"\nres = "android/res"\nicon = "@mipmap/ic_launcher"\n'
                               f'version_name = "{version}-dev.{sys.argv[1]}"\n'),
):
    assert text.count(old) == 1, old
    text = text.replace(old, new)
file.write_text(text)
PY
NDK_HOME=$ANDROID_NDK_HOME cargo quad-apk build --release
mkdir -p "$(dirname "$out")"
cp target/android-artifacts/release/apk/fall_city.apk "$out"
bt=$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)
# 판마다 같은 키로 서명했는지 지문으로 본다. 다르면 앞의 앱 위에 깔리지 않는다.
"$bt/apksigner" verify --print-certs "$out" | sed -nE 's/.*certificate SHA-256 digest: /인증서 /p' | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
badging=$("$bt/aapt2" dump badging "$out")
grep -E '^(package|application-label:|application: )' <<<"$badging"
grep -q "^package: name='io.github.aimenjoe.dev.fall_city'" <<<"$badging"
grep -q "^application-label:'Dev Fall City'" <<<"$badging"
grep -q "application-icon" <<<"$badging"
unzip -Z1 "$out" | grep -x 'lib/arm64-v8a/libfall_city.so'
"$bt/aapt2" dump xmltree "$out" --file AndroidManifest.xml | grep -q 'android:exported'
