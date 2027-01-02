# 길잡이 공통 CEL

기준은 release/v0.3 56e43908872d71bd40b2fbfd8823b6d0fcead444다. 인계된
FallCity-CEL-full-source-packed.zip의 SHA-256은
`3a7c8490a86cec6c41286254fb6a26733ce576835ee47a0989070610b279b866`이다.
manifest.json은 **렌더 당시**의 기록이다. source_git_blobs에 적힌 12개 파일은
../rig에서 그대로 쓴다. 617장 원본은 다시 넣지 않았다. 파일별 출처와 치수는
all_frames, 팔과 무기 검증은 anchor_compare, 헬멧과 장비 변경은 common-skin-log.json에 있다.

실행 시 cels, arc, palm, followups, gait, empty-runtime만 올린다.
gait.png는 인계본 gait-runtime.png와 동일하다. empty.png는 101칸 원본 비교용이다.
empty-runtime에 들어 있는 idle, breathing, jump-12는 추가 로드하지 않는다.
비무장 호흡은 C0, 5, 119, 125, 130, 136 순서다. 해당 자세의 목과 챙은
neutral-idle-anchors.json에서 읽은 값이고 가림값은 모두 0이다. 점프 중
얼굴과 목의 기준은 원본 동작 번호가 아니라 실제로 선택한 49–60번 칸에 맞춘다.
이동은 42 px/m, 넓은 베기 그림은 56 px/m에서 기존 0.76 배율을 적용한다.

## 별도 디렉터리에서 재현

저장소 루트에서 시작한다. 기존 Blender 리그, Python의 Pillow와 NumPy,
비교용 영상에는 ffmpeg와 DejaVu Sans가 필요하다. stage에서만 팩을 만든다.

```sh
work=$(mktemp -d)
cp tools/hero_motion/cel_*.py "$work/"
cp -R tools/hero_motion/rig "$work/"
cd "$work"
out="$PWD/cel-skin-full"
stage="$out/stage"
mkdir -p "$out/raw" "$out/baseline-anchors" "$stage/assets/hook" "$stage/src/hook" "$stage/web/sprites" "$stage/tools/hero_motion"
CEL_OUT="$out/raw" blender -b --factory-startup --threads 4 --python-exit-code 1 -P cel_skin_full_bake.py -- moves attacks empty gait
CEL_OUT="$out/baseline-anchors" blender -b --factory-startup --threads 2 --python-exit-code 1 -P cel_skin_baseline_anchors.py
cp -R rig "$stage/tools/hero_motion/"
cp "$out/raw/gait.json" "$stage/tools/hero_motion/rig/"
CEL_OUT="$out/raw" python3 "$stage/tools/hero_motion/rig/pack.py"
python3 cel_skin_stream_pack.py
python3 cel_skin_runtime_bundle.py
```

stage의 시트와 맵, runtime/empty-runtime.png, raw의 측정 표를 한 묶음으로
확인한다. 원래의 빈손 셀과 실제 셀의 픽셀 대응은 Rust 테스트
runtime_poses_match_canonical_skin_and_anchors에서 검사한다. 카메라와 배율은
건드리지 않고 두 장비 상태의 발바닥, 목도리, 손과 검끝을 같은 시점에 비교한다.

## 마지막 색상표 보정

위 명령으로 원본 팩을 만든 다음, 같은 작업 디렉터리에서 한 번 실행한다.

```sh
cp "$out/runtime/empty-runtime.png" "$stage/assets/hook/"
python3 cel_skin_palette.py "$stage/assets/hook" "$out/manifest.json"
```

저장소에 옮길 7장은 stage/assets/hook에 있다. 셀과 투명도는 유지하고
남색 중간톤만 밝힌다. 기존 SHA-256은 보정 전 값이며 post_pack.sha256은
게임에 넣은 값이다. gait-runtime.png와 낱장 비교용 파일은 원본으로 남긴다.

## 지상 후퇴 셀

위 617장은 #200 당시의 기록이다. 후퇴 연결 인계 ZIP의 SHA-256은
`cb41501cfef86e23bb5e427494073e6610de7312e5bd1b6b8999656963b02abb`이다.
기존 색상표와 3840×2880 크기를 유지한 채 C62–69와 C256–259를 교체하고
빈 C292–293을 사용했다. 직접 그리는 moves는 294칸이며 다른 시트는 그대로다.
rig/moves.py의 direct만 cel_backstep_pose와 cel_backstep_bridge를 사용한다.
다른 자세를 조립하는 move 내부나 공유 C241에는 이 교체를 적용하지 않는다.
기존 정지 동작도 C62, 63, 64, 68을 그대로 참조한다. 장비 위치와 가림 정보는
rig/cloth.json에서 pack.py --map으로 내보내고 --check로 확인한다.

## 지상 첫 베기

승인한 소스는 rig/first_cut_keys_v2.py와 rig/final_first_cut_pose.py다.
bake.py의 original_attack으로 발과 연계 자세를 얻고, attack으로 첫 베기의
렌더·앵커·검광을 함께 계산한다. P0·11·16과 후속타 시트는 유지한다.
최종 P9는 앞서 받은 전체 후보의 같은 칸을 대체한다. 기존 288×192,
피벗 (144,151), 56px/m와 표시 배율 0.76을 유지한다.

인계 ZIP의 SHA-256을 적용 순서대로 기록한다.

- 5키 V2 `4406044eac9d82a6ad32f585a597d1aa6bbdc3c1890a1d99550903ba29d5a343`
- 17자세 `6a9bf91e0c0859a336894d4c74a2e4827866c4b1150845eced8822cc802a25d7`
- P9 보정 `4479ab54b78be80e049d3116588fbdb24003f33803db7cee29802ccea98286b5`
