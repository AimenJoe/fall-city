"""Author in metres. A full running cycle consumes 88 world units."""

from math import tau
from __main__ import legs, boot
from followups import *

from scarf import flutter
from cling import cling, SWINGS, CUTS
from tumble import tumble, AIR, FLOOR

CLING = 141
TUMBLE = CLING + SWINGS + CUTS
COUNT = TUMBLE + AIR + FLOOR


def move(i):
    # 100 braces against the line, 101-116 keep running with it in hand.
    # Both feet follow the ground while the left fist stays on the rope grip.
    if i >= TUMBLE:
        return tumble(i - TUMBLE)
    if i >= CLING:
        return cling(i - CLING)
    idle = i < 8 or i >= 117
    idle_step = i if i < 8 else i - 109
    if i >= 117:
        i = 0
    brace = i == 100
    tow = i >= 100
    run = 8 <= i < 24 or 78 <= i < 94 or i > 100
    run = run and not idle
    carry = 38 <= i < 54 or 78 <= i < 100
    fly = 24 <= i < 30 or 94 <= i < 100
    hang = 32 <= i < 38
    start = 101 if i > 100 else 78 if i >= 78 else 8
    phase = (i if i < 78 else i - start) * tau / 16
    if idle:
        phase = idle_step * tau / 64
    wave = sin(phase * 2)
    z = 0.784 + 0.016 * wave
    x = -0.03
    lean = 9 + wave * 1.8
    yaw = -18 + 3 * wave
    turn = -7
    pitch = 32 + wave * 3
    boots = [boot(-1, -0.38), boot(1, 0.29)]
    if run:
        z = 0.742 - 0.061 * sin(2 * phase)
        lean = 23 - 4 * sin(2 * phase)
        turn = 15 * cos(phase)
        yaw = -turn * 1.45
        boots = []
        for j in [-1, 1]:
            f = (i - start + (8 if j < 0 else 0)) % 16
            # Hold the stance foot fixed relative to world travel for six ticks.
            coords = [
                (0.365, 0, -12),
                (0.235, 0, 0),
                (0.105, 0, 0),
                (-0.025, 0, 0),
                (-0.155, 0, 9),
                (-0.285, 0, 26),
                (-0.415, 0, 45),
                (-0.55, 0.095, 59),
                (-0.645, 0.235, 71),
                (-0.58, 0.33, 75),
                (-0.388, 0.35, 69),
                (-0.144, 0.316, 56),
                (0.115, 0.266, 34),
                (0.325, 0.201, 9),
                (0.47, 0.142, -9),
                (0.464, 0.062, -16),
            ]
            boots.append(boot(j, *coords[f]))
    if fly or hang:
        u = (i - 32) / 5 if hang else (i - (94 if i >= 94 else 24)) / 5
        z = 0.78
        lean = 10 - 19 * u if hang else 29 - 40 * u
        yaw = -23 + 40 * u
        boots = [
            boot(-1, -0.47 + 0.35 * u, 0.33 - 0.24 * u, 54 - 21 * u),
            boot(1, 0.26 - 0.38 * u, 0.398 - 0.275 * u, 13 + 28 * u),
        ]
        if hang:
            x = 0.205
            boots = [
                boot(-1, 0.29 - 0.61 * u, 0.12 + 0.19 * u, 36),
                boot(1, 0.64 - 0.57 * u, 0.28 - 0.21 * u, 28),
            ]
    if 30 <= i < 32:
        z, lean, x = [(0.49, 46, 0.087), (0.66, 23, 0.031)][i - 30]
    if carry:
        u = (i - 38) / 7 if i < 46 else 1
        if not run and not fly:
            z = 0.48 + 0.24 * u + 0.023 * wave
            x = 0.19 - 0.22 * u
            lean = 42 - 44 * u + 4 * wave
        else:
            lean *= 0.48
        yaw = -8
    if 54 <= i < 62:
        u = (i - 54) / 7
        x = 0.21 * sin(pi * u)
        lean = herm(u, [(0, -14), (0.32, 51), (0.61, 38), (1, 9)])
        z = 0.78 - 0.234 * sin(pi * u)
        yaw = -18 + 63 * sin(pi * u)
        boots[0] = boot(-1, -0.38, 0, 50 * sin(pi * u))
    if 62 <= i < 70:
        u = (i - 62) / 7
        x = -0.165 * sin(pi * (u**0.6))
        z = 0.765 - 0.182 * sin(pi * u)
        lean = herm(u, [(0, -24), (0.2, -36), (0.63, 34), (1, 9)])
        yaw = -32 + 43 * u
        pitch = -59 + 92 * u
        boots[1] = boot(1, 0.29, 0.052 * sin(pi * u), -26 * sin(pi * u))
    if 70 <= i < 78:
        u = (i - 70) / 7
        z = 0.72 - 0.23 * sin(pi * u)
        x = 0.19 * sin(pi * u)
        lean = 17 + 43 * sin(pi * u)
        yaw = -28
        boots = [
            boot(-1, -0.38 - 0.23 * sin(pi * u), 0, 56 * sin(pi * u)),
            boot(1, 0.29 + 0.17 * sin(pi * u)),
        ]
    if brace:
        # Sit back over the rear leg so the pull reads without lifting a sole.
        z, lean, x, yaw = 0.69, -4, -0.06, 0
        boots = [boot(-1, -0.42), boot(1, 0.34)]
    root = V((x, 0, z))
    C = T(root + V((0, 0, 0.08))) @ Y(lean) @ Z(yaw)
    B = {
        "Chest": C,
        "Pelvis": T(root) @ Z(turn),
        "Helm": at(C @ V((0.038, 0, 0.583)), yaw * 0.28 - 9, lean * 0.44),
    }
    for j, side, shoe in zip([-1, 1], "RL", boots):
        legs(B, j, shoe)
        shoulder = C @ V((0, j * 0.204, 0.313))
        target = shoulder + V(
            (0.31 if j < 0 else 0.395, j * 0.123, -0.32 if j < 0 else -0.18)
        )
        if run or fly:
            sweep = cos(phase) if run else 1 - 2 * u
            target = shoulder + V(
                (0.48 * j * sweep + 0.087, j * 0.117, -0.29 + 0.22 * j * sweep)
            )
            pitch = 96 + 67 * sweep
        if (hang or tow) and j > 0:
            target = V((25 / 42, j * 0.08, 47 / 42))
        elif hang:
            target = shoulder + V((-0.29, -0.13, -0.43))
            pitch = 146
        if carry:
            target = V(
                (
                    0.45 * (1 - u) + 0.345 * j + 0.046 * wave,
                    j * 0.07,
                    z + 0.808 - 0.324 * (1 - u),
                )
            )
        if 54 <= i < 62:
            target = shoulder + V((0.65 - 0.36 * u, j * 0.13, 0.46 - 0.96 * u))
        if 62 <= i < 70:
            target = shoulder + V((0.24 + j * 0.25 * sin(pi * u), j * 0.29, -0.28))
        if 70 <= i < 78:
            target = shoulder + V((j * 0.55, j * 0.16, -0.19))
            pitch = 168
        pole = V((-0.69, j * 0.84, -1))
        elbow, wrist = bend(shoulder, target, pole, 0.319, 0.398)
        if (hang or tow) and j > 0:
            assert (target - wrist).length < 0.001, (i, (target - shoulder).length)
        B["Arm." + side] = link(shoulder, elbow)
        B["Forearm." + side] = link(elbow, wrist)
        B["Hand." + side] = at(wrist, -14 if j < 0 else 33, pitch if j < 0 else 12, 8)
    if idle:
        flutter(B, 2 * phase, 11 + 5 * sin(2 * phase), 32)
    elif run:
        flutter(B, phase, -7, 29)
    elif fly:
        flutter(B, 3.7 * u, 23 - 56 * u, 25)
    else:
        flutter(B, 2 * phase, 1 + 0.32 * lean, 24)
    return B


def alternate(i):
    group, t = divmod(i, 12)
    age = [0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 13, 16][t]
    if group == 0:
        B = follow(rise, age)
        # Commit to the vertical cut at the first active tick.
        if 2 <= t <= 6:
            B = follow(rise, [2.5, 5, 6, 7, 7.5][t - 2])
    elif group == 1:
        B = follow(slam, [0, 3, 5, 7, 8, 9, 10, 11, 12, 15, 19, 23][t])
        if t < 3:
            legs(B, -1, boot(-1, -0.38, 0, 12 * t))
            legs(B, 1, boot(1, 0.35))
    else:
        B = pose(age)
        a = t * pi / 11
        legs(B, -1, boot(-1, -0.24 + 0.22 * sin(a), 0.22 + 0.15 * sin(a), 43))
        legs(B, 1, boot(1, 0.27 - 0.19 * sin(a), 0.25, 27))
        centre = V((0, 0, 0.796))
        spin = (
            T(centre)
            @ Y(
                herm(
                    t,
                    [
                        (0, -18),
                        (2, -75),
                        (3, -34),
                        (5, 77),
                        (7, 202),
                        (9, 318),
                        (11, 342),
                    ],
                )
            )
            @ T(-centre)
        )
        for name in B:
            B[name] = spin @ B[name]
    return B
