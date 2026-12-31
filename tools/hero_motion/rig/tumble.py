"""Thrown onto the back by the last blow. Six airborne poses, seven on the floor, and two
between them where the hips meet the floor before the shoulders."""

from __main__ import boot, legs
from followups import *
from scarf import flutter
from cling import foot

AIR = 6
FLOOR = 7
MEET = 2


def tumble(i):
    def key(*values):
        return values[i]

    meet = i >= AIR + FLOOR
    air = i < AIR or meet
    late = i >= 8 and not meet

    # Backward turn of the whole body about the pelvis, and its height.
    tilt = key(14, 27, 42, 56, 68, 77, 84, 91, 88, 90, 90, 90, 90, 66, 77)
    z = key(0.80, 0.77, 0.71, 0.62, 0.52, 0.42, 0.17, 0.27, 0.19, 0.17, 0.165, 0.165, 0.165, 0.29, 0.22)
    # Fold at the waist, thighs against the torso, and the two knees.
    fold = key(40, 44, 40, 32, 25, 20, -7, 13, 4, 0, 0, 0, 0, 26, 9)
    thigh = key(30, 47, 54, 52, 46, 40, 58, 34, 25, 12, 6, 4, 3, 48, 55)
    knee = key(0.80, 0.77, 0.75, 0.74, 0.73, 0.73, 0.67, 0.72, 0.76, 0.82, 0.85, 0.87, 0.87, 0.72, 0.69)
    # Arms trail the torso, slap the floor, and settle beside it.
    arm = key(66, 84, 98, 104, 103, 98, 38, 66, 35, 12, 8, 7, 7, 88, 62)
    nod = key(26, 24, 18, 11, 5, 0, -18, 16, -5, 4, 0, -2, -2, 6, -4)
    root = V((0, 0, 0))
    C = T(root + V((0, 0, 0.08))) @ Y(fold) @ Z(-24)
    B = {
        "Chest": C,
        "Pelvis": T(root) @ Z(-10),
        "Helm": at(C @ V((0.038, 0, 0.583)), -16, fold * 0.5 + nod),
    }
    for j in (-1, 1):
        swing = thigh + (13 if j < 0 else -9) * (1 if i < 9 or meet else 0.5)
        if j < 0 and late:
            # One knee stays up. A straight corpse reads as a plank.
            swing += key(*[0] * 8, 8, 17, 25, 28, 28)
        reach = knee - (key(*[0] * 8, 0.05, 0.14, 0.2, 0.22, 0.22) if j < 0 and late else 0)
        legs(B, j, foot(B["Pelvis"] @ V((0, j * 0.105, 0)), swing, reach, -0.6 * swing + 8))
    for side, j in [("R", -1), ("L", 1)]:
        shoulder = C @ V((0, j * 0.204, 0.313))
        a = rad(arm + ((6 if air else -16) if j > 0 else -4))
        reach = 0.63 if air else 0.6
        target = shoulder + V((sin(a) * reach, j * 0.16, -cos(a) * reach))
        elbow, wrist = bend(shoulder, target, V((-0.6, j * 0.9, -0.3)), 0.319, 0.398)
        B["Arm." + side] = link(shoulder, elbow)
        B["Forearm." + side] = link(elbow, wrist)
        # The blade follows the forearm, then drops flat along the floor.
        blade = 90 - (arm - 4) * 0.72 if i < 6 else key(*[90] * 13, 42, 66)
        B["Hand." + side] = at(wrist, 0, blade if j < 0 else 90 - arm, 8)
    spin = T(V((0.02, 0, z))) @ Y(-tilt)
    for name in B:
        B[name] = spin @ B[name]
    if not air:
        lie(B, i - AIR)
    flutter(
        B,
        1.3 * i,
        key(-34, -28, -20, -12, -6, 0, -8, -34, -18, -12, -12, -12, -12, -2, -5),
        key(26, 26, 24, 22, 20, 16, 8, 16, 7, 3, 2, 1, 0, 14, 11),
    )
    return B


def lie(B, i):
    """Settle with one knee up, so the figure doesn't read as a plank."""
    for j, side in [(-1, "R"), (1, "L")]:
        now = B["Boot." + side]
        rest = (
            boot(-1, 0.47)
            if j < 0
            else T((0.86, j * 0.12, 0.085)) @ Z(12) @ Y(-84)
        )
        k = [0, 0.12, 0.62, 1, 1, 1, 1][i]
        q = now.to_quaternion().slerp(rest.to_quaternion(), k)
        p = now.translation.lerp(rest.translation, k)
        if 0 < k < 1:
            p.z += 0.05
        # Both hips move with the bounce. Keep the ankle inside its reach.
        hip = B["Pelvis"] @ V((0, j * 0.105, 0))
        d = p - hip
        p = hip + d * min(1, 0.888 / d.length)
        # The knee folds towards the sky. The standing solver would fold it sideways.
        up, end = bend(hip, p, V((0.35, j * 0.25, 1)), 0.445, 0.45)
        B["Thigh." + side] = link(hip, up)
        B["Shin." + side] = link(up, end)
        B["Boot." + side] = T(p) @ q.to_matrix().to_4x4()
    p = B["Hand.R"].translation
    # The hilt slips flat onto the floor beside the leg.
    B["Hand.R"] = at(V((p.x, p.y, max(p.z, 0.08))), 6, 2, 34)
