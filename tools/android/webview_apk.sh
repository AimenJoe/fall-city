#!/usr/bin/env bash
# 개발판 웹을 여는 웹뷰 앱을 Gradle 없이 묶는다: aapt2, javac, d8, zipalign, apksigner. docs/decisions/0020-dev-apks.md
#   bash tools/android/webview_apk.sh 나갈.apk
# WEB_URL을 주면 그 주소를 여는 앱이 된다(시험용). 서명은 ~/.android/debug.keystore이고 없으면 새로 만든다.
set -euo pipefail
out=$(realpath -m "$1")
cd "$(dirname "$0")/../.."
bt=$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)
platform=$ANDROID_HOME/platforms/android-36/android.jar
key=$HOME/.android/debug.keystore
if [[ ! -f "$key" ]]; then
  mkdir -p "$(dirname "$key")"
  keytool -genkeypair -keystore "$key" -storepass android -keypass android -alias androiddebugkey \
    -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug,O=Android,C=US"
fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp -r android-web "$work/app"
if [[ -n "${WEB_URL:-}" ]]; then
  sed -i "s|String URL = \".*\"|String URL = \"$WEB_URL\"|" "$(find "$work/app" -name MainActivity.java)"
  grep -rqF "\"$WEB_URL\"" "$work/app/src"
  # 시험 서버는 https가 아니다. 올리는 앱에는 들어가지 않는다.
  if [[ "$WEB_URL" == http://* ]]; then
    sed -i 's|<application|<application android:usesCleartextTraffic="true"|' "$work/app/AndroidManifest.xml"
  fi
fi
mkdir "$work/classes" "$work/dex"
"$bt/aapt2" compile --dir android/res -o "$work/res.zip"
"$bt/aapt2" compile --dir android-web/res -o "$work/web.zip"
"$bt/aapt2" link -o "$work/app.apk" -I "$platform" --manifest "$work/app/AndroidManifest.xml" \
  --min-sdk-version 26 --target-sdk-version 36 \
  --version-code "$(git rev-list --count HEAD)" --version-name "web-$(git rev-parse --short=7 HEAD)" "$work/res.zip" "$work/web.zip"
find "$work/app/src" -name '*.java' -print0 | xargs -0 javac -nowarn -Xlint:-options -source 8 -target 8 \
  -bootclasspath "$platform:$bt/core-lambda-stubs.jar" -encoding UTF-8 -d "$work/classes"
find "$work/classes" -name '*.class' -print0 | xargs -0 "$bt/d8" --release --min-api 26 --lib "$platform" --output "$work/dex"
zip -qj "$work/app.apk" "$work/dex/classes.dex"
"$bt/zipalign" -f -p 4 "$work/app.apk" "$work/aligned.apk"
mkdir -p "$(dirname "$out")"
"$bt/apksigner" sign --ks "$key" --ks-pass pass:android --out "$out" "$work/aligned.apk"
# 네이티브 앱과 같은 키인지 지문으로 본다.
"$bt/apksigner" verify --print-certs "$out" | sed -nE 's/.*certificate SHA-256 digest: /인증서 /p' | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
"$bt/aapt2" dump badging "$out" | tee "$work/badging" | grep -E '^(package|application-label:|application: )'
grep -q "^package: name='io.github.aimenjoe.dev.fallcityweb'" "$work/badging"
grep -q "^application-label:'Web Fall City'" "$work/badging"
