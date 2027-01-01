# 뒤 회피 · 2027-01-01 15:27 KST 교정

이전 action_gif/prompts.txt의 BACKSTEP 요청과 C63 모사 지시를 폐기한다. 사용자 피드백으로 fa621db의 backstep-keyframe-gemini.webp도 최종 반려했다. 해당 그림이나 이전 뒤 회피 GIF, 비교 띠는 다음 요청에 첨부하지 않는다. 새로 생성한 그림은 없다.

## 사용할 참조

Neutral-Backstep.png만 첨부한다. 기존 armed-wide-reference.png의 인물 영역 166×242를 크기 변경 없이 오른쪽으로 30px, 위로 46px 옮겼다. 인물·검·복장 영역의 RGB가 원본과 일치한다. 기준 이미지는 검을 든 평상시이며 다음 동작의 기울기는 아래 지문을 따른다. Node 24.22.3 및 sharp 0.35.5에서 빈 출력 디렉터리로 이동해 실행한다.

    d=/path/to/fall-city/tools/nano_banana
    node "$d/backstep_balance/prepare-neutral.cjs" "$d/gait_original/armed-wide-reference.png"
    cmp Neutral-Backstep.png "$d/backstep_balance/Neutral-Backstep.png"

## GIF 요청문

Animate ONE short, controlled defensive step backward as a GIF, using the attached character exactly. Locked side view, facing screen right throughout. Start balanced on both feet. Soften the knees, lower the hips a little and push off with the front boot. Glide a short distance LEFT. Keep head and rib cage stacked above the pelvis and the supporting rear foot. Lean back only 5 to 15 degrees. The rightmost boot skims just above the ground and draws back under the hips. Keep the knee low. The rear boot absorbs the stop. Finish in a balanced guard, still facing right. Hold the short sword steady at waist level with the point diagonally up and right, wrist firm, other arm relaxed for balance. The character must look able to counter immediately at every instant. No stagger, stumble, arched spine, twisting, knee lift, airborne hop, extra step or run. Keep the same helmet, single glowing eye, navy workwear, short red neck wrap, sword hand and body proportions. No hook, long scarf tails, motion streaks, ground line or shadows. Fixed camera, fixed scale, generous margins, plain warm background, full figure and blade always visible.

## 검수와 적용

반려 원화의 투구 정점(533,78)과 허리띠(637,370)를 잇는 선은 수직에서 약 20° 벗어나고 앞코가 지지면보다 79px 높다. 수작업 화면 표점이며 실제 척추각·질량중심 측정값이 아니다. 검끝 방향과 들린 발만으로 통과시키지 않는다. C63은 수비 동작의 시점과 접점 참고에 한정한다.

- 감속 중에도 뒷발로 버티고 곧바로 반격할 수 있어야 한다. 머리와 골반의 수평차, 앞발 높이, 어깨 비틀림과 멈춘 뒤 추가 걸음 여부를 연속 확인한다. 과장되면 재요청한다.
- 무장 중립 회피의 기존 10틱, 후퇴량·무적·취소·장비 상태, 동적 목도리와 별도 갈고리 레이어를 유지한다. GIF의 실제 이동량과 길이를 이동 로직으로 쓰지 않는다. 대시와 공격도 무게중심, 안정적인 접지와 손목이 먼저이며 기존 셀의 과장까지 복제하지 않는다.
