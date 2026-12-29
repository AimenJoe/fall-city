#!/usr/bin/env bash
# 미리 보기 릴리스 dev의 파일을 갈아 끼운다. 정식 릴리스와 releases/latest는 건드리지 않는다.
#   bash tools/android/publish_dev.sh 파일...
# MOVE=1이면 제목과 태그도 이 커밋으로 옮긴다. 게임이 든 네이티브 APK를 올릴 때만 쓴다.
# KEEP=true면 새 판이 앞의 앱 위에 덮어 깔린다. DEV는 시험할 때 다른 이름의 릴리스를 쓰려고 둔다.
set -euo pipefail
dev=${DEV:-dev}
repo=$GITHUB_REPOSITORY
title="개발판 (${GITHUB_REF_NAME#release/})"

# 다 올라가 있는 파일의 커밋. 파일의 이름표 "이름 (커밋)"에 적어 둔다.
commit_of() {
  gh release view "$dev" --json assets --jq ".assets[] | select(.state == \"uploaded\" and .name == \"$1\") | .label" | sed -nE 's/.*\(([0-9a-f]{7,40})\)$/\1/p'
}
# 설명에는 실제로 올라가 있는 파일만 적는다.
notes() {
  local files
  files=$(gh release view "$dev" --json assets --jq '.assets[] | select(.state == "uploaded") | .name' 2>/dev/null || true)
  echo "개발 중인 판입니다. 정식판은 [Latest 릴리스](https://github.com/$repo/releases/latest)에 있습니다."
  echo
  if grep -qx fall-city-dev.apk <<<"$files"; then
    echo "- **fall-city-dev.apk**: 게임이 통째로 든 앱(Dev Fall City). 새 판은 다시 받아 깝니다. 지금 파일은 $(commit_of fall-city-dev.apk)입니다."
  fi
  if grep -qx fall-city-dev-web.apk <<<"$files"; then
    echo "- **fall-city-dev-web.apk**: [개발판 웹](https://dev--fall-city.netlify.app/)을 여는 앱(Web Fall City). 켤 때마다 최신 개발판이 떠서 다시 깔 일이 드뭅니다."
  fi
  if ! grep -q '\.apk$' <<<"$files"; then
    echo "아직 올라온 앱이 없습니다."
    return
  fi
  echo
  if [[ "${KEEP:-}" == true ]]; then
    echo "새 판은 앞의 앱 위에 덮어 깔고, 저장이 남습니다. 깔리지 않으면 앞의 앱을 지우고 깝니다. 지우면 저장이 사라집니다."
  else
    echo "**새 판은 앞의 앱을 지우고 깔아야 합니다. 지우면 저장이 사라집니다.**"
  fi
  echo
  echo "정식판과 따로 깔리고 저장도 따로입니다. Android 8 이상, 64비트 ARM 기기에서 됩니다."
}

# 늦게 끝났거나 다시 돌린 옛 실행이 새 판을 덮지 않는다. 함께 올리는 zip이 아니라 앱의 이름표로 본다.
for file in "$@"; do
  if [[ "$file" == *.apk ]]; then apk=$(basename "$file"); fi
done
now=$(commit_of "$apk" 2>/dev/null || true)
if [[ -n "$now" ]] && [[ $(gh api "repos/$repo/compare/$now...$GITHUB_SHA" --jq .status || true) == behind ]]; then
  echo "::notice::이미 더 새로운 판($now)이 올라가 있어 ${GITHUB_SHA:0:7}은 올리지 않는다."
  exit 0
fi
# 두 워크플로가 처음에 함께 만들 수 있다. 진 쪽은 이긴 쪽의 릴리스를 쓴다.
# 태그 자리는 갈래 이름으로 준다. 맨 앞이 아닌 커밋은 워크플로가 바뀌었을 때 거절될 수 있다.
if ! gh release view "$dev" >/dev/null 2>&1; then
  gh release create "$dev" --prerelease --target "$GITHUB_REF_NAME" --title "$title" --notes "$(notes)" || gh release view "$dev" >/dev/null
fi
# 이미 있는 파일은 지우고 올리므로, 올리다 끊기면 빈자리가 남지 않게 다시 해 본다.
failed=
for file in "$@"; do
  for try in 1 2 3; do
    if gh release upload "$dev" "$file#$(basename "$file") (${GITHUB_SHA:0:7})" --clobber; then break; fi
    if [[ $try == 3 ]]; then failed=1; else sleep $((try * 5)); fi
  done
done
# 설명과 태그는 파일이 올라간 뒤에 바꾼다. 그사이 다른 워크플로가 파일을 올렸으면 한 번 더 적는다.
for _ in 1 2 3; do
  text=$(notes)
  gh release edit "$dev" --notes "$text" >/dev/null
  if [[ "$(notes)" == "$text" ]]; then break; fi
done
if [[ -n "$failed" ]]; then
  echo "::error::올리지 못한 파일이 있다. 설명에는 올라가 있는 것만 적었다."
  exit 1
fi
if [[ "${MOVE:-}" == 1 ]]; then
  gh release edit "$dev" --title "$title" >/dev/null
  # 태그가 옮겨지지 않아도 받는 파일은 새것이다.
  git -c credential.helper= -c credential.helper='!gh auth git-credential' push -f origin "$GITHUB_SHA:refs/tags/$dev" ||
    echo "::warning::$dev 태그를 ${GITHUB_SHA:0:7}로 옮기지 못했다. 파일은 올라갔다."
fi
for file in "$@"; do
  echo "- https://github.com/$repo/releases/download/$dev/$(basename "$file") (${GITHUB_SHA:0:7})" | tee -a "$GITHUB_STEP_SUMMARY"
done
