#!/usr/bin/env bash
# Native 아티팩트를 받은 폴더($1)에서 GitHub Release에 붙일 파일만 $2에 모은다. 하나라도 없으면 실패한다.
set -euo pipefail
from=$1
to=$2
mkdir -p "$to"
cp "$from/desktop-Windows/FallCity-Windows.zip" "$from/desktop-macOS/FallCity-macOS.zip" \
  "$from/desktop-Linux/FallCity-Linux.tar.gz" "$from/ios-unsigned/FallCity-unsigned.ipa" "$to/"
cp "$from/android-arm64-test/target/android-artifacts/release/apk/fall_city.apk" "$to/FallCity-Android.apk"
# 다른 묶음은 라이선스를 안에 담는다. APK는 담지 않으므로 옆에 붙인다.
zip -qj "$to/FallCity-Android-licenses.zip" "$from"/android-arm64-test/assets/LICENSES.md "$from"/android-arm64-test/assets/type/*txt
ls -l "$to"
