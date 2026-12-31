"""Rising, digging and somersault cuts, sampled by tick.

Angles run clockwise on the page from straight ahead, like the ring of light.
"""

from __main__ import boot, legs
from followups import *
from scarf import flutter
from cling import foot

AGES = [0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 13, 16]
# The way back to rest, one pose a tick. Baked after the three dozen.
REST = [9, 11, 12, 14, 15]


def turned(degrees):
    return V((cos(rad(degrees)), 0, -sin(rad(degrees))))


def swing(B, way, reach, blade, other, roll=24):
    """One hand drives the blade, the other balances behind it."""
    C = B["Chest"]
    for side, j in [("R", -1), ("L", 1)]:
        shoulder = C @ V((0, j * 0.204, 0.313))
        if j < 0:
            target = shoulder + turned(way) * reach + V((0, -0.05, 0))
            pole = V((-0.5, -0.9, -0.5))
            hand = (0, blade, roll)
        else:
            target = shoulder + V(other)
            pole = V((-0.6, 0.9, -0.6))
            hand = (20, 40, 8)
        elbow, wrist = bend(shoulder, target, pole, 0.319, 0.398)
        B["Arm." + side] = link(shoulder, elbow)
        B["Forearm." + side] = link(elbow, wrist)
        B["Hand." + side] = at(wrist, *hand)


def body(t, x, z, lean, yaw, turn):
    root = V((x, 0, z))
    C = T(root + V((0, 0, 0.08))) @ Y(lean) @ Z(yaw)
    return {
        "Chest": C,
        "Pelvis": T(root) @ Z(turn),
        "Helm": at(C @ V((0.038, 0, 0.583)), yaw * 0.28 - 9, lean * 0.44),
    }


def rising(t):
    def key(*knots):
        return herm(t, knots)

    # Coil over the front knee, then the legs throw the blade overhead.
    B = body(
        t,
        key((0, 0), (2, 0.09), (4, 0.06), (8, 0.03), (16, -0.03)),
        key((0, 0.72), (1, 0.62), (2, 0.56), (3, 0.74), (4, 0.83), (8, 0.81), (11, 0.74), (16, 0.784)),
        key((0, 16), (2, 39), (3, 10), (5, -13), (8, -11), (12, 6), (16, 9)),
        key((0, -24), (2, -46), (3, 6), (5, 34), (8, 30), (16, -18)),
        key((0, -7), (2, -24), (4, 14), (9, 10), (16, -7)),
    )
    heel = key((0, 0), (2, 4), (3, 30), (5, 44), (8, 34), (12, 6), (16, 0))
    legs(B, -1, boot(-1, -0.38, 0, heel))
    legs(B, 1, boot(1, key((0, 0.29), (2, 0.36), (16, 0.29)), 0, 0))
    way = key((0, 74), (1, 98), (2, 104), (3, -58), (4, -88), (5, -104), (8, -112), (10, -92), (13, -30), (16, 52))
    blade = key((0, 30), (1, 21), (2, 17), (3, -80), (4, -108), (5, -126), (7, -138), (8, -138), (10, -112), (13, -46), (16, 32))
    reach = key((0, 0.46), (2, 0.52), (3, 0.69), (8, 0.69), (13, 0.5), (16, 0.44))
    s = key((0, 0), (3, 0.6), (5, 1), (9, 0.9), (16, 0))
    swing(B, way, reach, blade, (0.395 - 0.75 * s, 0.123 + 0.16 * s, -0.18 - 0.22 * s))
    flutter(B, 0.6 * t, key((0, 6), (2, 26), (4, 44), (7, 30), (11, 4), (16, 11)), 24)
    return B


def digging(t):
    def key(*knots):
        return herm(t, knots)

    # Rise onto the toes under a lifted blade, then drop the weight behind it.
    B = body(
        t,
        key((0, -0.03), (2, -0.1), (3, 0.06), (5, 0.12), (10, 0.1), (16, -0.03)),
        key((0, 0.80), (2, 0.85), (3, 0.62), (4, 0.53), (6, 0.52), (10, 0.57), (16, 0.784)),
        key((0, 2), (2, -17), (3, 34), (4, 46), (6, 48), (10, 42), (16, 9)),
        key((0, -24), (2, -42), (3, 14), (5, 30), (10, 22), (16, -18)),
        key((0, -7), (2, -22), (4, 16), (10, 10), (16, -7)),
    )
    heel = key((0, 6), (2, 26), (3, 34), (5, 40), (10, 34), (16, 0))
    legs(B, -1, boot(-1, -0.38, 0, heel))
    lift = key((0, 0.02), (2, 0.15), (3, 0), (16, 0))
    legs(B, 1, boot(1, key((0, 0.29), (2, 0.31), (3, 0.42), (11, 0.42), (16, 0.29)), lift, 0))
    way = key((0, -52), (1, -98), (2, -112), (3, 50), (4, 60), (6, 64), (10, 62), (16, 52))
    blade = key((0, -78), (1, -128), (2, -146), (3, 66), (4, 76), (6, 80), (10, 76), (13, 52), (16, 32))
    reach = key((0, 0.55), (2, 0.66), (3, 0.55), (5, 0.36), (10, 0.36), (16, 0.44))
    s = key((0, 0), (2, 0.5), (4, 1), (10, 0.8), (16, 0))
    swing(B, way, reach, blade, (0.395 - 0.78 * s, 0.123 + 0.16 * s, -0.18 + 0.05 * s))
    flutter(B, 0.6 * t, key((0, 4), (2, 16), (4, -38), (7, -26), (11, 2), (16, 11)), 24)
    return B


def somersault(t):
    def key(*knots):
        return herm(t, knots)

    spin = key((0, 0), (2, -24), (3, 58), (4, 122), (5, 186), (6, 241), (7, 285), (8, 315), (10, 344), (13, 357), (16, 360))
    edge = key((0, 172), (1, 206), (2, 226), (3, 426), (4, 502), (5, 551), (6, 580), (7, 597), (8, 609), (10, 636), (13, 706), (16, 752))
    tuck = key((0, 0), (2, 0.55), (4, 1), (7, 0.85), (11, 0.2), (16, 0))
    B = body(t, 0, 0.796, 12 + 21 * tuck, key((0, -20), (2, -44), (4, 22), (9, 18), (16, -18)), 0)
    for j, a, b in [(-1, -18, 34), (1, 24, 62)]:
        hip = B["Pelvis"] @ V((0, j * 0.105, 0))
        legs(B, j, foot(hip, a + (b - a) * tuck, 0.68 - 0.15 * tuck, 26 + 20 * tuck))
    local = edge - spin
    swing(
        B,
        local - 8 * (1 - tuck),
        key((0, 0.5), (3, 0.69), (6, 0.69), (8, 0.6), (16, 0.46)),
        local,
        (0.16 - 0.38 * tuck, 0.24, -0.2 - 0.05 * tuck),
    )
    flutter(B, 0.7 * t, key((0, 20), (3, 6), (8, 10), (16, 20)), 20)
    centre = V((0, 0, 0.796))
    whole = T(centre) @ Y(spin) @ T(-centre)
    for name in B:
        B[name] = whole @ B[name]
    return B


def aloft(B, spin, front, rear):
    """Lift a standing cut off the ground. The hips hang where the somersault turns, and
    each leg is a swing from the hip, a length and how far the toes point."""
    centre = V((0, 0, 0.796))
    shift = centre - B["Pelvis"].translation
    for name in B:
        B[name] = T(V((shift.x, 0, shift.z))) @ B[name]
    for j, (way, reach, toes) in ((-1, rear), (1, front)):
        legs(B, j, foot(B["Pelvis"] @ V((0, j * 0.105, 0)), way, reach, toes))
    whole = T(centre) @ Y(spin) @ T(-centre)
    for name in B:
        B[name] = whole @ B[name]
    return B


def level(t):
    """First of three in the air. A flat cut thrown out of a leaping split."""
    from __main__ import attack

    def key(*knots):
        return herm(t, knots)

    split = key((0, 0.35), (2, 0.1), (3, 1), (6, 0.9), (11, 0.35), (16, 0))
    return aloft(
        attack(1, t),
        key((0, 0), (2, -8), (3, 9), (7, 6), (16, 0)),
        (24 + 46 * split, 0.68 + 0.1 * split, 26 - 40 * split),
        (-18 - 46 * split, 0.68 + 0.12 * split, 26 + 44 * split),
    )


def lifting(t):
    """Second of three. Knees up under a low blade, then the whole body opens behind it."""
    from __main__ import attack

    def key(*knots):
        return herm(t, knots)

    tuck = key((0, 0.6), (2, 1), (3, 0.25), (5, 0), (9, 0.1), (16, 0.3))
    arch = key((0, 0), (3, 0.6), (5, 1), (9, 0.8), (14, 0.1), (16, 0))
    # One tick before it lands the blade shows in front of the knees, on its way up. On the
    # tick that lands it is already past the foe and over the head.
    blow = key((0, 0.6), (1, 1.5), (2, 2.55), (3, 3.8), (4, 4.7), (6, 6.3), (9, 9), (16, 16))
    return aloft(
        attack(2, blow),
        key((0, 6), (2, 16), (3, -8), (5, -26), (9, -22), (16, 0)),
        (16 + 58 * tuck - 14 * arch, 0.72 - 0.2 * tuck + 0.14 * arch, 26 + 34 * arch),
        (-24 + 70 * tuck - 14 * arch, 0.74 - 0.22 * tuck + 0.12 * arch, 26 + 40 * arch),
    )


def throwing(t):
    """The one that throws. Both hands haul the blade over a full turn of the body."""
    from __main__ import attack

    def key(*knots):
        return herm(t, knots)

    blow = key((0, 1), (1, 2.2), (2, 3.6), (3, 6), (4, 7), (8, 9), (11, 13), (16, 22.5))
    tuck = key((0, 0.2), (2, 0.3), (3, 0), (4, 0.2), (6, 1), (8, 1), (11, 0.4), (16, 0))
    trail = key((0, 0.3), (2, 1.25), (3, 1), (5, 0.4), (7, 0), (16, 0))
    heels = key((0, 0.2), (2, 1), (3, 0), (16, 0))
    return aloft(
        attack(3, blow),
        key((0, 0), (2, -20), (3, 8), (4, 60), (5, 118), (6, 176), (7, 230), (8, 276), (10, 330), (13, 356), (16, 360)),
        (24 + 60 * tuck - 50 * trail, 0.7 - 0.18 * tuck + 0.08 * trail - 0.2 * heels, 26 + 20 * tuck + 20 * trail + 24 * heels),
        (-18 + 70 * tuck - 52 * trail, 0.7 - 0.18 * tuck + 0.12 * trail - 0.26 * heels, 26 + 20 * tuck + 30 * trail + 24 * heels),
    )


# The three cuts of an air combo keep a pose for every tick.
COMBO = [level, lifting, throwing]
COUNT = 51 + 17 * len(COMBO)


def cut(i):
    if i >= 51:
        group, t = divmod(i - 51, 17)
        return COMBO[group](t)
    ages = AGES if i < 36 else REST
    group, t = divmod(i % 36, len(ages))
    return [rising, digging, somersault][group](ages[t])


def tip(B):
    """Clockwise degrees of the blade tip about the middle of the body."""
    p = B["Hand.R"] @ V((0.793, 0, 0))
    return round(m.degrees(m.atan2(0.728 - p.z, p.x)))
