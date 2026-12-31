"""Bind the extended handle and both hands to the courier rig."""

import forge
from forge import *

added = len(parts)
# mesh() reads forge.bone. Rebinding the star-imported name here would leave
# every new part on the bone forge used last.
# Rear wrap and pommel, rigidly bound to the sword hand.
forge.bone = "Hand.R"
band((-0.181, 0, 0), (0.025, 0.025), 0.225, hide, Y(90))
for x in (-0.107, -0.154, -0.201, -0.248):
    band((x, 0, 0), (0.027, 0.027), 0.009, navy, Y(90))
ball((-0.298, 0, 0), (0.028, 0.037, 0.037), gold)
weapon.extend(o for o, _ in parts[added:])
forge.bone = "Forearm.L"
lathe(
    "Support cuff",
    [(0.248, 0.055, 0.055), (0.327, 0.051, 0.051), (0.383, 0.045, 0.045)],
    ink,
)

# The original forge has already parented its meshes. Attach the new
# rear grip and support cuff to the same pose bones before animation.
for obj, name in parts[added:]:
    obj.parent = actor
    obj.parent_type = "BONE"
    obj.parent_bone = name
    obj.matrix_basis = T((0, -rig.bones[name].length, 0))

# tick, torso, pelvis, weight, hips, lean, heel, arm azimuth, reach, wrist height,
# blade yaw, pitch, roll, offhand, scarf lift
ready = (0, -18, -7, -0.03, 0.80, 9, 0, -28, 0.329, 0.851, -14, 31, 8, 33, -7)
high = (10, -31, -18, -0.086, 0.785, -15, 0, -40, 0.244, 1.67, -10, -116, 149, 155, -28)
rise = [
    (0, 51, 23, 0.114, 0.62, 26, 33, 38, 0.34, 0.76, 71, 24, 55, 140, 4),
    (1, 30, 13, 0.08, 0.531, 39, 33, 18, 0.415, 0.649, 47, 34, 106, 158, 15),
    (2, 13, 7, 0.097, 0.554, 40, 38, 2, 0.55, 0.641, 20, 34, 158, 170, 25),
    (3, 8, 5, 0.136, 0.661, 31, 42, -6, 0.629, 0.88, 2, 4, 180, 181, 15),
    (4, 3, 1, 0.113, 0.738, 17, 36, -9, 0.603, 1.245, -6, -27, 180, 191, -2),
    (6, -13, -7, 0.018, 0.805, -4, 21, -18, 0.426, 1.61, -12, -72, 176, 185, -33),
    (8, -26, -15, -0.071, 0.797, -14, 7, -32, 0.264, 1.695, -13, -106, 163, 170, -38),
    high,
    (12, -29, -15, -0.073, 0.749, -6, 0, -45, 0.38, 1.446, -21, -77, 60, 106, -16),
    (14, -21, -9, -0.042, 0.735, 12, 0, -34, 0.44, 0.978, -20, -3, 16, 48, 12),
    (16, *ready[1:]),
]
slam = [
    (0, -36, -20, -0.104, 0.774, -18, 0, -45, 0.237, 1.64, -11, -124, 119, 140, -26),
    (2, -43, -23, -0.126, 0.729, -23, 0, -68, 0.23, 1.537, -12, -132, 42, 107, -21),
    (3, -28, -9, -0.059, 0.695, -15, 9, -55, 0.25, 1.562, -10, -132, 5, 124, -16),
    (4, -8, 13, 0.049, 0.726, 6, 30, -24, 0.427, 1.64, -8, -109, 3, 149, 0),
    (5, 17, 27, 0.146, 0.682, 28, 43, -12, 0.594, 1.38, -4, -66, 0, 171, 24),
    (6, 34, 35, 0.211, 0.583, 48, 56, -5, 0.574, 0.737, -2, -4, 0, 193, 44),
    (7, 41, 38, 0.238, 0.49, 57, 59, -7, 0.484, 0.461, -4, 20, 0, 198, 60),
    (9, 43, 33, 0.219, 0.455, 59, 51, -12, 0.422, 0.401, -6, 20, 2, 184, 26),
    (12, 32, 27, 0.166, 0.523, 47, 36, -18, 0.378, 0.484, -12, 24, 6, 157, -19),
    (15, 12, 9, 0.093, 0.61, 30, 24, -26, 0.327, 0.648, -21, 33, 13, 103, -21),
    (19, -13, -6, -0.018, 0.781, 11, 4, -32, 0.336, 0.824, -19, 27, 12, 44, 12),
    (23, *ready[1:]),
]


def follow(keys, t):
    def channel(col, time):
        return herm(time, [(row[0], row[col]) for row in keys])

    yaw, turn, x, z, lean, heel, hand, reach, height, blade, tilt, roll, back, _ = [
        channel(i, t) for i in range(1, 15)
    ]
    root = V((x, 0, z))
    C = T(root + V((0, 0, 0.08))) @ Y(lean) @ Z(yaw)
    B = {
        "Pelvis": T(root) @ Z(turn),
        "Chest": C,
        "Helm": at(C @ V((0.038, 0, 0.583)), yaw * 0.28 - 9, lean * 0.44),
    }
    for side, j in [("R", -1), ("L", 1)]:
        hip = B["Pelvis"] @ V((0, 0.105 * j, 0))
        pivot = V((0.231, 0, -0.108))
        lift = heel if j < 0 else 0
        foot = (
            T((j * 0.466, j * 0.135, 0.108))
            @ Z(j * 12)
            @ T(pivot)
            @ Z(lift * 0.36)
            @ Y(lift)
            @ T(-pivot)
        )
        knee, end = bend(hip, foot.translation, V((1, j * 0.56, 0)), 0.445, 0.45)
        assert (end - foot.translation).length < 0.001, (
            t,
            side,
            (hip - foot.translation).length,
        )
        B["Thigh." + side] = link(hip, knee)
        B["Shin." + side] = link(knee, end)
        B["Boot." + side] = foot
        shoulder = C @ V((0, j * 0.204, 0.313))
        if j < 0:
            target = shoulder + Z(hand) @ V((reach, 0, 0))
            target.z = height
            elbow, wrist = bend(shoulder, target, V((-0.48, -0.42, -1)), 0.319, 0.322)
            grip = at(wrist, blade, tilt, roll)
            grip.translation += 0.083 * (
                wrist - elbow
            ).normalized() + grip.to_3x3() @ V((0.033, 0, 0))
            B["Hand.R"] = grip
        else:
            target = shoulder + Z(back) @ V((0.484, 0, -0.17))
            elbow, wrist = bend(shoulder, target, V((-0.42, 1, -1)), 0.319, 0.322)
            B["Hand.L"] = at(wrist, back, 12)
        B["Arm." + side] = link(shoulder, elbow)
        B["Forearm." + side] = link(elbow, wrist)
    # Let the left hand intercept the moving grip, then lock both arms to
    # one rigid hilt. The two endings share the catch but release separately.
    linked = keys is slam
    time = t + 11 if linked else t
    mix = (
        herm(t, [(0, 1), (12, 1), (17, 0)])
        if linked
        else herm(t, [(0, 0), (3, 0), (9, 1), (11, 1), (16, 0)])
    )
    if mix > 0:
        path = [
            (3, 0.99, -0.21, 0.898),
            (4, 0.92, -0.2, 1.25),
            (6, 0.54, -0.127, 1.666),
            (8, 0.32, -0.074, 1.845),
            (10, 0.087, -0.047, 1.875),
        ]
        if linked:
            path.extend(
                [
                    (11, -0.039, -0.077, 1.881),
                    (13, -0.216, -0.14, 1.84),
                    (14, -0.089, -0.075, 1.802),
                    (15, 0.53, -0.038, 1.71),
                    (16, 0.977, -0.04, 1.39),
                    (17, 1.10, -0.047, 0.776),
                    (18, 1.04, -0.068, 0.48),
                    (20, 0.976, -0.081, 0.427),
                    (23, 0.91, -0.089, 0.523),
                    (28, 0.597, -0.184, 0.789),
                ]
            )
        else:
            path.extend(
                [
                    (11, 0.142, -0.061, 1.81),
                    (12, 0.314, -0.149, 1.514),
                    (14, 0.643, -0.235, 1.016),
                    (16, 0.47, -0.34, 0.87),
                ]
            )
        desired = V([herm(time, [(row[0], row[k]) for row in path]) for k in (1, 2, 3)])
        grip.translation = grip.translation.lerp(desired, mix)
        axis = grip.to_3x3() @ V((1, 0, 0))
        spacing = 0.183
        tuck = mix * max(0, min(1, (desired.z - 1.05) / 0.54))
        B["Helm"].translation += V((-0.097, 0, -0.067)) * tuck

        def shoulder_base(j):
            return C @ V((0, j * 0.204, 0.313)) + V((0.155, j * 0.044, 0.090)) * tuck

        # Each shoulder must reach its own handle station, even at contact.
        for _ in range(5):
            for j in [-1, 1]:
                start = shoulder_base(j)
                end = grip.translation - (axis * spacing if j > 0 else V())
                travel = end - start
                if travel.length > 0.714:
                    grip.translation -= (travel.length - 0.714) * travel.normalized()
        for side, j in [("R", -1), ("L", 1)]:
            start = shoulder_base(j)
            free = B["Hand." + side]
            if j < 0:
                point = grip.translation
            else:
                catch = grip @ V((-spacing, 0, 0))
                # The supporting hand leads with the elbow outside the helm.
                point = free.translation.lerp(catch, mix) + V(
                    (0.32, 0.18, 0.08)
                ) * 4 * mix * (1 - mix)
                # Pre-align the free glove to the catch, then turn both hands
                # with the hilt as it passes over the helmet.
                destination = grip @ X(155)
                if not linked and t < 9:
                    destination = at(point, -12, -112, 315)
                rot = free.to_quaternion().slerp(destination.to_quaternion(), mix)
                B["Hand.L"] = T(point) @ rot.to_matrix().to_4x4()
            height_mix = max(0, min(1, (point.z - 1.1) / 0.54))
            pole = V((-0.42 + 1.43 * height_mix, j * (0.83 + 1.5 * height_mix), -1))
            elbow, end = bend(start, point, pole, 0.319, 0.322 + mix * 0.076)
            B["Hand." + side].translation = end
            B["Arm." + side] = link(start, elbow)
            B["Forearm." + side] = link(elbow, end)
    for k in (0, 1):
        p = C @ V((-0.122, 0.045 * k, 0.426))
        for i in range(8):
            lag = t - (0.38 * i + 0.36 * k) * min(1, max(0, (keys[-1][0] - t) / 3))
            Q = (
                T(p)
                @ Z(180 + channel(1, lag) * 0.34 - 12 * k)
                @ Y(-channel(14, lag) + 18 * k + 10 * sin(i * 0.96 - lag * 0.73))
            )
            B[f"Ribbon{k}.{i}"] = Q
            p = Q @ V((0.154 - 0.02 * k, 0, 0))
    if linked:
        # Visual jump only. Compress on the last planted pose, arc through
        # five airborne samples, then plant on the existing hit frame.
        air = max(0, t * (6 - t) / 9)
        dz = (0.19 * air - 0.065 * (1 - air)) if t < 6 else 0
        for name in B:
            B[name].translation.z += dz
        for side, j in [("R", -1), ("L", 1)]:
            boot = B["Boot." + side]
            boot.translation.z -= dz
            boot.translation += air * V(
                (0.088 if j > 0 else -0.069, 0, 0.29 if j > 0 else 0.32)
            )
            boot = boot @ Y((12 if j > 0 else 31) * air)
            hip = B["Pelvis"] @ V((0, j * 0.105, 0))
            knee, end = bend(hip, boot.translation, V((1, j * 0.56, 0)), 0.445, 0.45)
            assert (end - boot.translation).length < 0.001
            B["Thigh." + side] = link(hip, knee)
            B["Shin." + side] = link(knee, end)
            B["Boot." + side] = boot
    return B
