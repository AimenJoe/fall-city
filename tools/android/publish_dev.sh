#!/usr/bin/env bash
# 미리 보기 릴리스 dev의 파일을 갈아 끼운다. 정식 릴리스와 releases/latest는 건드리지 않는다.
#   bash tools/android/publish_dev.sh 파일...
# MOVE=1이면 태그와 설명도 이 커밋으로 옮긴다. 게임이 든 네이티브 APK를 올릴 때만 쓴다.
set -euo pipefail
title="개발판 (${GITHUB_REF_NAME#release/})"
notes=$(cat <<TEXT
개발 중인 판입니다. 정식판은 [Latest 릴리스](https://github.com/$GITHUB_REPOSITORY/releases/latest)에 있습니다.

- **fall-city-dev.apk**: 게임이 통째로 든 앱. 새 판은 다시 받아 깝니다. 지금 파일은 ${GITHUB_SHA:0:7}입니다.
- **fall-city-dev-web.apk**: [개발판 웹](https://dev--fall-city.netlify.app/)을 여는 앱. 켤 때마다 최신 개발판이 뜹니다.

둘 다 정식판과 따로 깔리고 저장도 따로입니다. Android 8 이상, 64비트 ARM 기기에서 됩니다.
TEXT
)
# 두 워크플로가 처음에 함께 만들 수 있다. 진 쪽은 이긴 쪽의 릴리스를 쓴다.
if ! gh release view dev >/dev/null 2>&1; then
  gh release create dev --prerelease --target "$GITHUB_SHA" --title "$title" --notes "$notes" || gh release view dev >/dev/null
fi
if [[ "${MOVE:-}" == 1 ]]; then
  gh api -X PATCH "repos/$GITHUB_REPOSITORY/git/refs/tags/dev" -f sha="$GITHUB_SHA" -F force=true --silent
  gh release edit dev --prerelease --title "$title" --notes "$notes"
fi
gh release upload dev "$@" --clobber
for file in "$@"; do
  echo "- https://github.com/$GITHUB_REPOSITORY/releases/download/dev/$(basename "$file") (${GITHUB_SHA:0:7})" | tee -a "$GITHUB_STEP_SUMMARY"
done
