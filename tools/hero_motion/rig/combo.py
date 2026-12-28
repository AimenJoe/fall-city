"""Ground combo as one continuous phrase. 11 ticks separate the starts.

A flat one-handed cut wraps round the left hip. The wrist turns over there,
the elbow opens the rising backhand, and the off hand finds the hilt in the air.
Blade roll: 90 is palm up with the thumb outside, 0 thumb up, -90 palm down.
"""

from followups import *

# The stance, in the columns of the three tables below.
READY = (
    (-0.03, 0.80, -7, -18, 9, 0),
    (-23, -41, 0.80, -0.48, -0.42, -1, -14, 31, 8),
    (33, -19, 0.80, -0.42, 1, -1),
)
# The first drawing already has the blade low behind, where a run carries it.
# tick: pelvis x z, hips, ribs, lean, bank
BODY = [
    (0, -0.12, 0.74, -22, -46, 10, 2),
    (1, -0.20, 0.67, -36, -72, 10, 4),
    (2, 0.03, 0.66, 6, -22, 17, 2),
    (3, 0.45, 0.61, 43, 58, 29, -4),
    (4, 0.45, 0.58, 50, 72, 22, -6),
    (5, 0.39, 0.57, 54, 82, 16, -7),
    (6, 0.35, 0.57, 56, 90, 13, -7),
    (8, 0.31, 0.57, 53, 94, 11, -6),
    (11, 0.26, 0.56, 45, 88, 15, -4),
    (12, 0.25, 0.54, 24, 58, 24, -2),
    (13, 0.27, 0.58, 6, 34, 25, 0),
    (14, 0.31, 0.66, -6, 14, 19, 2),
    (15, 0.20, 0.76, -13, -8, 4, 4),
    (16, 0.08, 0.80, -17, -20, -6, 5),
    (18, -0.06, 0.82, -20, -30, -11, 5),
    (20, -0.13, 0.79, -20, -33, -10, 3),
    (22, -0.17, 0.69, -20, -36, -4, 0),
    (23, -0.18, 0.86, -22, -40, -13, 0),
    (24, -0.20, 0.95, -20, -41, -19, 0),
    (25, -0.14, 0.98, -9, -28, -15, 0),
]
# tick: arm azimuth, rise, length, elbow pole x y z, blade yaw, pitch, roll
SWORD = [
    (0, -118, -46, 0.84, -0.4, -0.5, -1, -160, 14, 34),
    (1, -146, -22, 0.86, -0.3, -0.5, -1, -166, -34, 62),
    (2, -70, -20, 0.93, -0.6, -0.4, -1, -130, -22, 76),
    (3, -20, -11, 0.99, -0.2, -0.5, -1, 11, -21, 66),
    (4, 30, -15, 0.96, 0.3, -0.5, -1, 54, -26, 66),
    (5, 72, -18, 0.90, 0.8, -0.2, -0.8, 106, -20, 72),
    (6, 104, -20, 0.84, 1, 0.2, -0.7, 152, -6, 80),
    (7, 118, -23, 0.82, 1, 0.3, -0.6, 170, 3, 76),
    (8, 124, -25, 0.81, 1, 0.4, -0.5, 176, 8, 64),
    (11, 126, -27, 0.78, 1, 0.4, 0, 179, 14, 14),
    (12, 92, -20, 0.62, 1, -0.1, 1, 168, 26, -36),
    (13, 24, -12, 0.76, 0.7, -0.5, 1.2, 142, 56, -78),
    (14, -8, 9, 0.95, 0.2, -1, 0.3, 14, 27, -106),
    (15, -14, 38, 0.98, 0.2, -1, -0.2, 0, -64, -126),
    (16, -20, 60, 0.98, 0.2, -1, -0.2, -14, -94, -134),
    (17, -22, 66, 0.97, 0.3, -1, -0.1, -18, -111, -124),
    (18, -22, 68, 0.96, 0.4, -1, 0, -17, -121, -104),
    (20, -18, 68, 0.95, 0.6, -1, 0, -14, -132, -62),
    (22, -14, 68, 0.93, 0.8, -1, 0, -11, -138, -28),
    (23, -10, 70, 0.93, 0.9, -1, 0, -10, -140, -14),
    (24, -6, 72, 0.94, 1, -1, 0, -8, -141, -4),
    (25, 10, 72, 0.95, 1, -1, 0, -6, -140, 0),
]
# tick: azimuth, rise, length, elbow pole
GUARD = [
    (0, 25, -17, 0.84, -0.36, 1, -1),
    (1, 18, -14, 0.88, -0.3, 1, -1),
    (2, 70, -30, 0.72, -0.4, 1, -1),
    (3, 130, -34, 0.60, -0.9, 0.8, 0.1),
    (5, 150, -20, 0.52, -1, 0.3, 0.4),
    (8, 158, -16, 0.50, -1, 0.2, 0.5),
    (11, 165, -20, 0.54, -1, 0.3, 0.4),
    (14, 172, -20, 0.88, -1, 0.5, -0.4),
    (17, 162, -36, 0.86, -1, 0.6, -0.4),
    (20, 110, -48, 0.76, -0.8, 1, -0.4),
    (22, 48, -26, 0.70, -0.2, 1, -0.6),
    (23, 22, 22, 0.74, 0.6, 1, -0.4),
    (24, 8, 58, 0.90, 1, 1.2, -0.2),
    (25, 0, 74, 0.92, 1, 1.4, 0),
]
# If no cut follows, each of the first two opens back into the stance.
REST = {
    1: (
        [(16, *READY[0])],
        [
            (13, 62, -40, 0.70, 0.6, -0.2, -0.8, 84, 44, 24),
            (14, 18, -44, 0.76, 0, -0.4, -1, 34, 46, 16),
            (16, *READY[1]),
        ],
        [(16, *READY[2])],
    ),
    2: (
        [(16, *READY[0])],
        [
            (12, -28, 58, 0.80, 0.3, -1, -0.5, -20, -92, -14),
            (13, -32, 28, 0.80, -0.1, -0.8, -1, -22, -44, 0),
            (14, -30, -8, 0.82, -0.4, -0.5, -1, -20, 0, 8),
            (16, *READY[1]),
        ],
        [(14, 60, -34, 0.74, -0.4, 1, -1), (16, *READY[2])],
    ),
}
ARM = 0.319, 0.405


def ray(azimuth, rise):
    return Z(azimuth) @ Y(-rise) @ V((1, 0, 0))


def swing(hit, t):
    """Hits 1 and 2, and hit 3 until the off hand closes on the hilt."""
    start = 11 * (hit - 1)
    tables = [BODY, SWORD, GUARD]
    if hit in REST and t > 11:
        tables = [
            [(k[0] - start, *k[1:]) for k in rows if k[0] - start <= 11] + rest
            for rows, rest in zip(tables, REST[hit])
        ]
        start = 0

    def read(rows):
        return [
            herm(start + t, [(k[0], k[c]) for k in rows])
            for c in range(1, len(rows[0]))
        ]

    (x, z, turn, yaw, lean, bank), sword, guard = map(read, tables)
    root = V((x, 0, z))
    C = T(root + V((0, 0, 0.08))) @ X(bank) @ Y(lean) @ Z(yaw)
    B = {
        "Pelvis": T(root) @ Z(turn),
        "Chest": C,
        "Helm": at(C @ V((0.038, 0, 0.583)), yaw * 0.28 - 9, lean * 0.44),
    }
    for side, j, row in [("R", -1, sword), ("L", 1, guard)]:
        azimuth, rise, length, px, py, pz = row[:6]
        shoulder = C @ V((0, j * 0.204, 0.313))
        hand = shoulder + ray(azimuth, rise) * length * sum(ARM)
        elbow, hand = bend(shoulder, hand, V((px, py, pz)), *ARM)
        B["Arm." + side] = link(shoulder, elbow)
        B["Forearm." + side] = link(elbow, hand)
        B["Hand." + side] = at(hand, *(row[6:] if j < 0 else (azimuth, -rise * 0.6)))
    return B
