#!/usr/bin/env bash
# native.yml과 같은 키를 ~/.android에 둔다. KEYSTORE_B64가 비어 있으면 빌드 도구가 이번에만 쓰는 키를 만든다.
set -euo pipefail
if [[ -z "${KEYSTORE_B64:-}" ]]; then
  echo "::warning::이번에만 쓰는 키로 서명한다. 다음 APK는 앱을 지우고 설치해야 한다."
  exit 0
fi
mkdir -p ~/.android
printf '%s' "$KEYSTORE_B64" | base64 -d > ~/.android/debug.keystore
