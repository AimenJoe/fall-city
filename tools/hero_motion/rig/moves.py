"""Author in metres. A running cycle consumes 132 world units, a hauling one 88."""

from math import tau
from __main__ import legs, boot
from followups import *

from scarf import flutter
from cling import cling, SWINGS, CUTS, READY
from tumble import tumble, AIR, FLOOR, MEET
from cuts import cut as alternate, body, swing, throwing, tip

CLING = 141
LYING = AIR + FLOOR
TUMBLE = CLING + SWINGS + CUTS
SKID = TUMBLE + LYING
HURL = SKID + 3
STOP = HURL + 8
AIR = STOP + 4
HANG = AIR + 10
# Half steps for the two air rows, then turning about in the air and on the rope.
# A three-quarter view and a front view of each. The game mirrors the first one.
TURNS = [(27, -42), (27, -84), (CLING + 2, -42), (CLING + 2, -84)]
# Let go of a fast rope: stretch along the flight, then draw the knees back in.
SOAR = HANG + len(TURNS)
# On the rope with the next hook held out, then the sword coming round to the back while
# the left hand reaches for the line. Which pose it borrows, where the right glove is, and
# the blade. The last two rise from the ground with the arm.
AIMS = SOAR + 4
ROUND = AIMS + len(READY)
SWEEP = [
    (34, (0.13, -0.17, -0.5), 72),
    (34, (-0.08, -0.17, -0.52), 108),
    (34, (-0.43, -0.15, -0.2), 178),
    (34, (-0.43, -0.15, 0.13), 214),
    (AIR + 1, (0.13, -0.17, -0.5), 66),
    (AIR, (0.02, -0.17, -0.52), 90),
]
# Pulled along the floor faster than legs can run: lean back, heel first, the sword behind.
DRAG = ROUND + len(SWEEP)
# Let down until the boots find the floor: toes first with the fist still up on the rope,
# then the knees give while the arm and the sword come down to the front.
LAND = DRAG + 4
# The hips meet the floor before the back does.
SIT = LAND + 3
# The blade on its way between the front and the back, over a standing body and then over
# the first two poses of a jump.
OVER = SIT + MEET
TURNOVER = [
    (0, (0.2, -0.16, -0.36), 62),
    (0, (0.02, -0.22, -0.3), 96),
    (0, (-0.17, -0.2, -0.42), 130),
    (AIR, (0.16, -0.17, -0.46), 62),
    (25, (-0.02, -0.2, -0.46), 98),
    # A blade still overhead from the launching cut comes back over the shoulder.
    (51, (-0.2, -0.2, 0.42), 245),
    # From the first cut in the air down past the feet into the second.
    (68, (0.2, -0.2, -0.4), 45),
    (69, (-0.02, -0.22, -0.44), 104),
    # Hanging by one fist, the sword slides down off the back to the hip.
    (158, (-0.2, -0.2, -0.36), 109),
    # The other fist goes up to the rope while the sword sinks to the hip.
    (187, (-0.16, -0.2, -0.42), 117),
    # Landing at a run with the sword still overhead: it falls through the front.
    (31, (0.3, -0.18, -0.06), -20),
]
# An attack knocked away on the way in. The blade is already hooked under it and lifting on
# the tick the sparks fly, then it carries on over the head. Where the hand is from the
# shoulder, the blade, then the body: forward, up, lean, chest, hips, rear heel, front boot.
CATCH = OVER + len(TURNOVER)
KNOCK = [
    ((-4, 0.6, -44), (0.13, 0.7, 13, 22, 16, 34, 0.45)),
    ((-46, 0.68, -86), (0.09, 0.79, -5, 34, 18, 40, 0.42)),
    ((-88, 0.66, -128), (0.03, 0.8, -11, 26, 10, 28, 0.36)),
    ((22, 0.56, -6), (0.02, 0.76, 6, -4, -2, 10, 0.31)),
]
# The same in the air, then a run with the blade gone over the shoulder, then the slide in
# with the point kept low ahead. The last one starts that slide with the sword still behind.
HOOKS = [
    (26, (0.5, -0.12, 0.03), -44),
    (27, (0.42, -0.14, 0.36), -84),
    (28, (0.44, -0.15, -0.2), -6),
    (12, (-0.36, -0.2, 0.1), 196),
    (71, (0.27, -0.2, -0.36), 27),
    (72, (0.26, -0.2, -0.32), 20),
    (73, (0.24, -0.2, -0.26), 11),
    (74, (0.24, -0.2, -0.26), 9),
    (75, (0.25, -0.2, -0.27), 12),
    (76, (0.27, -0.19, -0.32), 21),
    (77, (0.29, -0.16, -0.35), 28),
    (71, (0.12, -0.22, -0.3), 56),
    # The first ticks of a step back: from behind, from low ahead, from over the shoulder.
    (62, (0.04, -0.22, -0.3), 84),
    (63, (0.24, -0.2, -0.3), 22),
    (62, (0.3, -0.2, -0.2), -10),
    (62, (0.12, -0.2, 0.36), -106),
    # A slide in that starts from rest takes the sword back past the hip.
    (71, (-0.04, -0.22, -0.22), 98),
    # Running with the hook drawn, seven steps where the sword still comes past the hip.
    *[(106 + k, (-0.02, -0.22, -0.24), 95) for k in range(7)],
]
# On the floor with the fist still up on the rope: soles flat, then the same twelve frames of
# the hanging cut over planted boots.
STAND = CATCH + len(KNOCK) + len(HOOKS)
# Struck with the sword behind or down: it stays there while the body folds.
STRUCK = [
    (159, (-0.2, -0.2, -0.36), 128),
    (160, (-0.22, -0.2, -0.3), 136),
    (161, (-0.24, -0.2, -0.3), 142),
]
# Struck from behind: the hips are shoved ahead of the head and the legs trail. The sword stays
# on the side where it was.
SHOVED = [(150, 0.6, 142), (24, 0.58, 14)]
# Landing with the sword still over the shoulder: it starts down the front.
TOPPLE = [(31, (0.2, -0.2, 0.34), -74)]
# The same bare stance with the hook out, the sword left behind by a run that has just stopped.
TRAILED = [(100, (-0.2, -0.2, -0.34), 138)]
# A dash through the air that started with the sword in front: it swings down past the belly.
SWOOPS = [(201, (0.24, -0.22, -0.3), 46), (202, (0.02, -0.22, -0.36), 98)]
# The blade that fell through the front on landing, a step before it rests. Then the second
# tick of a slide in that began at rest.
SETTLES = [(31, (0.32, -0.19, -0.2), 10), (72, (-0.16, -0.21, -0.3), 134)]
COUNT = STAND + 1 + CUTS + len(STRUCK) + len(SHOVED) + len(TOPPLE) + len(TRAILED) + len(SWOOPS) + len(SETTLES) + 2
# Ground passing under one frame of the sixteen.
PACE = 132 / 42 / 16


def trail(j, x, z, pitch):
    """A boot in the air, placed by its ankle."""
    ankle = boot(j, 0, 0, pitch).translation
    return boot(j, x - ankle.x, z - ankle.z, pitch)


def carried(pose, spot, blade, moving=True):
    """Another pose with the right glove and the blade put elsewhere."""
    B = move(pose) if moving else alternate(pose)
    shoulder = B["Arm.R"].translation
    elbow, wrist = bend(shoulder, shoulder + V(spot), V((-0.69, -0.84, -1)), 0.319, 0.398)
    B["Arm.R"] = link(shoulder, elbow)
    B["Forearm.R"] = link(elbow, wrist)
    B["Hand.R"] = at(wrist, -14, blade, 8)
    return B


def knock(k):
    (way, reach, blade), (x, z, lean, yaw, turn, heel, front) = KNOCK[k]
    B = body(0, x, z, lean, yaw, turn)
    legs(B, -1, boot(-1, -0.43, 0, heel))
    legs(B, 1, boot(1, front))
    # The free arm swings back as the sword goes up.
    s = [0.75, 1, 0.8, 0.25][k]
    swing(B, way, reach, blade, (0.395 - 0.75 * s, 0.123 + 0.16 * s, -0.18 - 0.16 * s))
    flutter(B, 0.8 * k, [30, 38, 24, 12][k], 24)
    return B


def planted(k):
    """The hanging cut with the boots on the floor. The hips stay where they hung."""
    B = move(CLING + SWINGS + k)
    legs(B, -1, boot(-1, -0.27, 0, 13))
    legs(B, 1, boot(1, 0.2))
    return B


def shoved(k):
    B = body(0, 0.16, 0.9, -40, 8, 2)
    legs(B, -1, trail(-1, -0.46, 0.5, 74))
    legs(B, 1, trail(1, -0.24, 0.34, 56))
    way, reach, blade = SHOVED[k]
    swing(B, way, reach, blade, (-0.32, 0.2, 0.2))
    flutter(B, 1.4, 48, 26)
    return B


def move(i, gait=None):
    if i > STAND + CUTS:
        i -= STAND + CUTS + 1
        if i < len(STRUCK):
            return carried(*STRUCK[i])
        i -= len(STRUCK)
        return shoved(i) if i < len(SHOVED) else carried(*(TOPPLE + TRAILED + SWOOPS + SETTLES)[i - len(SHOVED)])
    if i > STAND:
        return planted(i - STAND - 1)
    if CATCH + len(KNOCK) <= i < STAND:
        return carried(*HOOKS[i - CATCH - len(KNOCK)])
    if CATCH <= i < STAND:
        return knock(i - CATCH)
    if OVER <= i < STAND:
        j = i - OVER
        return carried(*TURNOVER[j], moving=not 5 <= j < 8)
    if SIT <= i < STAND:
        return tumble(LYING + i - SIT)
    if AIMS <= i < ROUND:
        return cling(SWINGS + CUTS + i - AIMS)
    land = 3 if i == STAND else i - LAND if i >= LAND else None
    drag = i - DRAG if DRAG <= i < LAND else None
    if drag is not None or land is not None:
        i = 100
    if i >= ROUND:
        return carried(*SWEEP[i - ROUND])
    soar = i - SOAR if i >= SOAR else None
    if soar is None and i >= HANG:
        pose, yaw = TURNS[i - HANG]
        return {name: Z(yaw) @ bone for name, bone in move(pose).items()}
    if soar is None and i >= AIR:
        i = (24.5 if i < AIR + 5 else 94.5) + (i - AIR) % 5
    # 100 braces against the line, 101-116 keep running with it in hand.
    # Both feet follow the ground while the left fist stays on the rope grip.
    # 3 brake against the old heading, then 8 throw a foe without a floor below.
    # The last 4 dig the heel in and settle after a run.
    skid = i - SKID if SKID <= i < HURL else None
    hurl = HURL <= i < STOP
    stop = i - STOP if STOP <= i < AIR else None
    if hurl:
        i += 54 - HURL
    elif skid is not None or stop is not None or soar is not None:
        i = 0
    elif i >= TUMBLE:
        return tumble(i - TUMBLE)
    elif i >= CLING:
        return cling(i - CLING)
    idle = skid is None and stop is None and soar is None and (i < 8 or i >= 117)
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
    z = 0.784 + (0.026 if idle else 0.016) * wave
    x = -0.03
    lean = 9 + wave * 1.8
    yaw = -18 + 3 * wave
    turn = -7
    pitch = 32 + wave * (6 if idle else 3)
    boots = [boot(-1, -0.38), boot(1, 0.29)]
    if run and start != 101:
        phase = (i - start) * tau / 16
        # Two long steps with air between them. Each stance foot stays on one
        # spot of the world for five frames while the hips pass over it.
        z = 0.845 - 0.047 * cos(2 * phase - pi / 2)
        x = 0
        lean = 19 + 4 * cos(2 * phase - pi / 2)
        turn = -14 * cos(phase)
        yaw = 19 * cos(phase)
        boots = []
        for j in [-1, 1]:
            f = (i - start + (8 if j < 0 else 0)) % 16
            coords = [
                (0.40, 0, -13),
                (0.40 - PACE, 0, 0),
                (0.40 - 2 * PACE, 0, 0),
                (0.40 - 3 * PACE, 0, 13),
                (0.40 - 4 * PACE, 0, 47),
                (-0.60, 0.09, 70),
                (-0.68, 0.24, 88),
                (-0.60, 0.39, 99),
                (-0.40, 0.44, 97),
                (-0.14, 0.43, 80),
                (0.12, 0.39, 56),
                (0.35, 0.33, 29),
                (0.50, 0.25, 6),
                (0.57, 0.16, -10),
                (0.55, 0.08, -17),
                (0.49, 0.025, -17),
            ]
            if start == 78:
                # A crab overhead: low boots, a sixth planted frame, a deep knee.
                coords = [
                    (0.50, 0, -13),
                    (0.50 - PACE, 0, 0),
                    (0.50 - 2 * PACE, 0, 0),
                    (0.50 - 3 * PACE, 0, 5),
                    (0.50 - 4 * PACE, 0, 24),
                    (0.50 - 5 * PACE, 0, 50),
                    (-0.62, 0.08, 66),
                    (-0.61, 0.17, 76),
                    (-0.48, 0.23, 73),
                    (-0.29, 0.25, 61),
                    (-0.07, 0.24, 45),
                    (0.16, 0.21, 27),
                    (0.36, 0.17, 8),
                    (0.50, 0.12, -9),
                    (0.57, 0.065, -15),
                    (0.56, 0.02, -15),
                ]
            boots.append(boot(j, *coords[f]))
        if start == 78:
            z = 0.765 - 0.075 * cos(2 * phase - 1.35)
            lean = 2 - 7 * cos(2 * phase - 1.35)
    if run and start == 101:
        # Hauling takes short, grounded steps: 88 units a cycle.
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
        if fly:
            # Push off long, fold at the top, then let the boots feel for the floor.
            def key(*v):
                return herm(u, list(zip((0, 0.28, 0.52, 0.76, 1), v)))

            z = key(0.92, 0.86, 0.79, 0.83, 0.88)
            lean = key(4, 13, 26, 11, -4)
            yaw = key(-26, -14, 0, 11, 17)
            boots = [
                boot(
                    -1,
                    key(-0.53, -0.48, -0.33, -0.31, -0.33),
                    key(0.0, 0.15, 0.36, 0.25, 0.09),
                    key(74, 70, 55, 38, 27),
                ),
                boot(
                    1,
                    key(0.25, 0.28, 0.21, 0.20, 0.19),
                    key(0.42, 0.42, 0.37, 0.2, 0.05),
                    key(16, 14, 20, 6, -9),
                ),
            ]
        if hang:
            x = 0.205
            boots = [
                boot(-1, 0.29 - 0.61 * u, 0.12 + 0.19 * u, 36),
                boot(1, 0.64 - 0.57 * u, 0.28 - 0.21 * u, 28),
            ]
    if 30 <= i < 32:
        z, lean, x = [(0.49, 46, 0.087), (0.66, 23, 0.031)][i - 30]
        pitch = [32, 40][i - 30]
    if carry:
        u = (i - 38) / 7 if i < 46 else 1
        if not run and not fly:
            z = 0.48 + 0.24 * u + 0.023 * wave
            x = 0.19 - 0.22 * u
            lean = 42 - 44 * u + 4 * wave
        elif fly:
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
    if drag is not None:
        z, lean, x = [(0.67, -6, -0.02), (0.61, -17, 0.07), (0.555, -28, 0.15), (0.57, -25, 0.135)][drag]
        yaw = [6, 14, 20, 18][drag]
        turn = [-4, -8, -10, -10][drag]
        boots = [
            boot(-1, [-0.42, -0.26, 0.02, -0.02][drag], 0, [8, 6, -6, -4][drag]),
            boot(1, [0.42, 0.58, 0.72, 0.69][drag], 0, [-5, -13, -22, -19][drag]),
        ]
    if land is not None:
        z, lean, x = [(0.86, 3, -0.01), (0.76, 5, -0.03), (0.68, 5, -0.05), (0.885, 1, 0)][land]
        yaw = [-30, -20, -9, -26][land]
        turn = [-12, -10, -8, -10][land]
        boots = [
            boot(-1, [-0.2, -0.32, -0.4, -0.27][land], 0, [30, 14, 3, 6][land]),
            boot(1, [0.17, 0.27, 0.33, 0.19][land], 0, [24, 4, 0, 0][land]),
        ]
    if skid is not None:
        # The face already points the new way. Both soles still bite the old one.
        z, lean, x = [(0.58, 37, 0.03), (0.61, 34, 0.09), (0.68, 29, 0.15)][skid]
        yaw = [24, 13, -2][skid]
        turn = [12, 5, -4][skid]
        boots = [
            boot(-1, -0.5, 0, [6, 17, 34][skid]),
            boot(1, [0.13, 0.17, 0.24][skid], 0, [-9, -4, 0][skid]),
        ]
    if stop is not None:
        z, lean, x = [(0.70, -7, -0.10), (0.625, 9, -0.05), (0.69, 21, 0), (0.76, 15, -0.02)][stop]
        yaw = [16, 6, -8, -15][stop]
        turn = [-10, -6, -6, -7][stop]
        boots = [
            boot(-1, [-0.40, -0.41, -0.39, -0.38][stop], 0, [30, 21, 8, 0][stop]),
            boot(1, [0.49, 0.45, 0.36, 0.29][stop], [0, 0, 0.03, 0][stop], [-17, 0, 7, 0][stop]),
        ]
    if soar is not None:
        z, x = [(0.93, 0.02), (0.92, 0.04), (0.89, 0.03), (0.85, 0.01)][soar]
        lean = [44, 55, 46, 33][soar]
        yaw = [-30, -34, -24, -12][soar]
        turn = [-12, -10, -8, -7][soar]
        boots = [
            trail(-1, *[(-0.66, 0.42, 112), (-0.77, 0.58, 122), (-0.68, 0.44, 112), (-0.5, 0.36, 88)][soar]),
            trail(1, *[(-0.44, 0.24, 92), (-0.64, 0.4, 108), (-0.32, 0.36, 82), (0.1, 0.42, 40)][soar]),
        ]
    if hurl:
        u = (i - 54) / 7
        s = sin(pi * u)
        z, x = 0.80, 0.06 * s
        lean = herm(u, [(0, -21), (0.32, 43), (0.61, 34), (1, 16)])
        boots = [
            boot(-1, -0.27 - 0.27 * s, 0.24 + 0.1 * s, 40 + 25 * s),
            boot(1, 0.31 - 0.2 * s, 0.33 - 0.12 * u, 16 + 12 * s),
        ]
    # Only the dedicated ground sheet changes. Other poses reference the original run.
    if gait is not None:
        walk, bare = gait
        phase = (i - 8) * tau / 16
        turn = -(10 if walk else 15) * cos(phase)
        yaw = (11 if walk else 20) * cos(phase - 0.28)
        if walk:
            z = 0.857 - 0.024 * cos(2 * phase - 0.32)
            lean = 6 + 1.5 * sin(2 * phase)
            boots = []
            for j in [-1, 1]:
                f = (i - 8 + (8 if j < 0 else 0)) % 16
                # Nine contacts, including double support as the weight changes feet.
                xz = (0.39 - f * PACE / 2, 0, [-9, 0, 0, 0, 0, 0, 4, 12, 30][f]) if f <= 8 else [
                    (-0.43, 0.04, 40), (-0.36, 0.09, 45), (-0.19, 0.13, 36),
                    (0.02, 0.13, 18), (0.23, 0.1, 0), (0.37, 0.065, -10),
                    (0.425, 0.03, -12),
                ][f - 9]
                boots.append(boot(j, *xz))
        else:
            lean = 17 + 3 * sin(2 * phase)
            z = 0.84 - 0.061 * sin(2 * phase)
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
            sweep = (cos(phase) if tow else -cos(phase)) if run else 1 - 2 * u
            target = shoulder + V(
                (0.48 * j * sweep + 0.087, j * 0.117, -0.29 + 0.22 * j * sweep)
            )
            pitch = 96 + 67 * sweep
            if run and start == 8 and j < 0:
                # The sword trails low. It only sways, the free arm pumps.
                target = shoulder + V(
                    (-0.27 - 0.17 * sweep, -0.2, -0.43 + 0.1 * abs(sweep))
                )
                pitch = 147 + 13 * sweep
        if gait is not None:
            # Free hand counter-swings with the opposite thigh. The blade trails the wrist.
            arm = -j * cos(phase - 0.32)
            if j < 0 and not bare:
                target = shoulder + V((-0.23 + 0.18 * arm, -0.19, -0.42 + 0.09 * arm))
                pitch = 148 + 11 * cos(phase - 0.65)
            elif walk:
                target = shoulder + V((0.04 + 0.34 * arm, j * 0.11, -0.59 + 0.1 * arm * arm))
            else:
                target = shoulder + V((0.13 + 0.43 * arm, j * 0.13, -0.3 + 0.22 * arm))
        if fly:
            target = shoulder + V(
                (key(0.30, 0.42, 0.40, 0.36, 0.30), 0.2, key(0.33, 0.12, -0.16, -0.02, 0.22))
                if j > 0
                else (
                    key(-0.36, -0.33, -0.12, 0.17, 0.27),
                    -0.2,
                    key(-0.34, -0.37, -0.45, -0.37, -0.22),
                )
            )
            pitch = key(143, 137, 104, 58, 27)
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
            if j < 0:
                # The free hand ends on the hilt behind the shoulder.
                grab = max(0, min(1, (i - 58) / 3))
                target = target.lerp(shoulder + V((-0.2, 0.05, 0.13)), grab)
        if 62 <= i < 70:
            target = shoulder + V((0.24 + j * 0.25 * sin(pi * u), j * 0.29, -0.28))
        if 70 <= i < 78:
            target = shoulder + V((j * 0.55, j * 0.16, -0.19))
            pitch = 168
        if skid is not None:
            target = shoulder + V(
                [(-0.45, -0.2, -0.17), (-0.4, -0.18, -0.27), (-0.27, -0.15, -0.4)][skid]
                if j < 0
                else [(0.5, 0.17, 0.03), (0.47, 0.14, -0.07), (0.4, 0.12, -0.2)][skid]
            )
            pitch = [158, 146, 120][skid]
        if drag is not None and j < 0:
            target = shoulder + V([(0.1, -0.21, -0.22), (-0.12, -0.24, -0.26), (-0.27, -0.22, -0.4), (-0.24, -0.22, -0.41)][drag])
            pitch = [71, 112, 146, 141][drag]
        if land is not None:
            target = (
                shoulder + V([(-0.29, -0.1, -0.46), (-0.12, -0.19, -0.43), (0.13, -0.17, -0.41), (-0.27, -0.12, -0.46)][land])
                if j < 0
                else V([(0.07, 0.05, 1.95), (17 / 42, 0.05, 67 / 42), (21 / 42, 0.06, 55 / 42), (0.07, 0.05, 1.95)][land])
            )
            pitch = [100, 82, 58, 98][land]
        if stop is not None:
            target = shoulder + V(
                [(-0.3, -0.22, -0.4), (-0.17, -0.2, -0.27), (0.12, -0.18, -0.27), (0.26, -0.13, -0.37)][stop]
                if j < 0
                else [(0.42, 0.24, 0.02), (0.44, 0.2, -0.1), (0.42, 0.15, -0.2), (0.4, 0.13, -0.19)][stop]
            )
            pitch = [140, 108, 74, 40][stop]
        if soar is not None:
            target = shoulder + V(
                [(-0.42, -0.2, -0.3), (-0.5, -0.2, -0.17), (-0.46, -0.2, -0.3), (-0.36, -0.2, -0.4)][soar]
                if j < 0
                else [(0.4, 0.16, 0.42), (0.52, 0.16, 0.3), (0.5, 0.18, 0.2), (0.45, 0.2, 0.12)][soar]
            )
            pitch = [150, 162, 152, 138][soar]
        pole = V((-0.69, j * 0.84, -1))
        elbow, wrist = bend(shoulder, target, pole, 0.319, 0.398)
        if (hang or tow) and j > 0:
            assert (target - wrist).length < 0.001, (i, (target - shoulder).length)
        B["Arm." + side] = link(shoulder, elbow)
        B["Forearm." + side] = link(elbow, wrist)
        B["Hand." + side] = at(wrist, -14 if j < 0 else 33, pitch if j < 0 else 12, 8)
        if land is not None and j > 0:
            B["Hand.L"] = at(wrist, [0, 12, 24, 0][land], [-90, -52, -18, -90][land], [0, 3, 6, 0][land])
    if soar is not None:
        flutter(B, 1.2 * soar, 20, 24)
    elif drag is not None:
        flutter(B, 0.8 * drag, -14, 26)
    elif land is not None:
        flutter(B, 0.9 * land, [30, 40, 22, 18][land], 22)
    elif stop is not None:
        flutter(B, 0.9 + 0.8 * stop, [-14, 19, 27, 17][stop], 26)
    elif skid is not None:
        flutter(B, 1.9 + 0.7 * skid, [-16, -4, 5][skid], 20)
    elif idle:
        flutter(B, 2 * phase, 11 + 5 * sin(2 * phase), 32)
    elif run:
        flutter(B, phase, -7, 29)
    elif fly:
        flutter(B, 4.6 * u, herm(u, [(0, 44), (0.5, 4), (1, -44)]), 25)
    else:
        flutter(B, 2 * phase, 1 + 0.32 * lean, 24)
    return B


def tips():
    """Where the sword points in each cut cell. The ring of light reads these."""
    cuts = [alternate(i) for i in range(36)]
    cuts += [move(i) for i in range(CLING + SWINGS, TUMBLE)]
    turns = [tip(B) for B in cuts]
    return [turns[i : i + CUTS] for i in range(0, len(turns), CUTS)] + [
        [tip(throwing(t)) for t in range(17)]
    ]

# Dedicated render entries only. Composed poses still borrow the old move()
# so this never alters the shared hook, throw or cut families.
def direct(i, gait=None):
    if gait is None:
        if 62 <= i <= 69:
            from cel_backstep_pose import backstep_pose
            return backstep_pose(i, move, legs, boot)
        if 256 <= i <= 259 or i in (292, 293):
            from cel_backstep_bridge import bridge_pose
            return bridge_pose(i, move, legs, boot)[0]
    return move(i, gait)
