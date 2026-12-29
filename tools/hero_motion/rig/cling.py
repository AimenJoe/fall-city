"""Hang from the rope by the left hand. The sword stays in the right."""

from __main__ import legs
from followups import *
from scarf import flutter

SWINGS = 6
CUTS = 12
# Tick of each cut cell. The arm crosses the front on the first live tick.
AGES = [0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 13, 16]
# The sword waits on the back while the right hand holds the next hook out. The glove on
# the hilt comes first, then the arm round the clock from straight up, forwards first.
READY = [None] + [40 * n for n in range(1, 9)]


def foot(hip, swing, reach, point):
    """Dangle one boot at an angle from its hip. No sole touches anything."""
    ankle = hip + V((reach * sin(rad(swing)), 0, -reach * cos(rad(swing))))
    return T(ankle) @ Y(point)


def cling(i):
    ready = i - SWINGS - CUTS if i >= SWINGS + CUTS else None
    cut = AGES[i - SWINGS] if ready is None and i >= SWINGS else None
    # 0 swings backwards with the boots thrown ahead, 1 rushes forward.
    u = i / (SWINGS - 1) if i < SWINGS else 0.46
    kick = 0
    arm = 214 + 10 * u
    twist = 0
    if cut is not None:
        # Clockwise from straight up. One windmill, matching the ring of light.
        arm = herm(
            cut,
            [(0, 232), (2, 318), (3, 512), (4, 582), (5, 618), (7, 648), (9, 653), (16, 579)],
        )
        twist = herm(cut, [(0, 0), (2, -26), (4, 34), (7, 21), (16, 0)])
        kick = herm(cut, [(0, 0), (2, -13), (4, 24), (8, 11), (16, 0)])
    look = 0
    if ready:
        arm = READY[ready]
        twist = 30 * sin(rad(arm))
        look = -9 * cos(rad(arm))
    root = V((-0.02, 0, 0.86))
    lean = -9 + 24 * u + 0.3 * kick
    C = (
        T(root + V((0, 0, 0.08)))
        @ Y(lean * 0.6)
        @ X(13)
        @ Z(-31 + twist)
    )
    B = {
        "Chest": C,
        "Pelvis": T(root) @ Y(lean) @ Z(-12 + 0.4 * twist),
        "Helm": at(C @ V((0.038, 0, 0.583)), -14 + 0.2 * twist, lean * 0.35 - 7 + look),
    }
    trail = 31 - 69 * u - kick
    for j, swing, reach, point in [
        (-1, trail - 9, 0.79 - 0.05 * u, 34 + 21 * u),
        (1, trail + 21, 0.62, 30 + 24 * u),
    ]:
        legs(B, j, foot(B["Pelvis"] @ V((0, j * 0.105, 0)), swing, reach, point - swing))
    for side, j in [("R", -1), ("L", 1)]:
        shoulder = C @ V((0, j * 0.204, 0.313))
        if j > 0:
            target = V((0.07, 0.05, 1.95))
            pole = V((0.8, 1, -0.2))
            turn = (0, -90, 0)
        elif ready == 0:
            # On the hilt behind the shoulder, where a throw also draws it from.
            target = shoulder + V((-0.2, 0.05, 0.13))
            pole = V((-0.5, -0.8, 0.5))
            turn = (0, 200, 24)
        else:
            a = rad(arm)
            way = V((sin(a), 0, cos(a)))
            target = shoulder + way * (0.56 if i < SWINGS else 0.69)
            target.y -= 0.07
            pole = V((-0.5, -0.8, -0.6))
            turn = (0, arm - 90 - (26 if i < SWINGS else 0), 90 if i < SWINGS else 24)
        elbow, wrist = bend(shoulder, target, pole, 0.319, 0.398)
        if j > 0:
            assert (target - wrist).length < 0.001, (i, (target - shoulder).length)
        B["Arm." + side] = link(shoulder, elbow)
        B["Forearm." + side] = link(elbow, wrist)
        B["Hand." + side] = at(wrist, *turn)
    flutter(B, 1.1 * i, 70 - 62 * u, 15)
    return B
