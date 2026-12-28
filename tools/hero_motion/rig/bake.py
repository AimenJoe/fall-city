"""Run from here with Blender 4.3, --python-exit-code 1 -P bake.py -- attacks or moves."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from followups import *

dest = Path(os.environ.get("CEL_OUT", "/tmp/cel-frames"))
dest.mkdir(parents=True, exist_ok=True)
# Orthographic side camera avoids camera-relative sliding between planted soles.
cam = b.data.cameras.new("Side")
s.camera = b.data.objects.new("Side", cam)
s.collection.objects.link(s.camera)
cam.type = "ORTHO"
s.camera.rotation_euler = (pi / 2, 0, 0)
s.cycles.samples = 5
for side in "RL":
    yoke = ball((0, 0, 0), (0.096, 0.096, 1), blue)
    yoke.name = "Seam" + side
    yoke.rotation_mode = "QUATERNION"


def render(B, group, i, armed=True):
    bind(B)
    for obj in weapon:
        obj.hide_render = not armed
    for side, j in [("R", -1), ("L", 1)]:
        a = B["Chest"] @ V((0, j * 0.13, 0.295))
        v = B["Arm." + side].translation - a
        obj = b.data.objects["Seam" + side]
        obj.location = a + v * 0.5
        obj.rotation_quaternion = v.to_track_quat("Z", "Y")
        obj.scale.z = v.length * 0.5 + 0.058
    w, h, ppm = (
        (192, 192, 42)
        if group == "moves"
        else (288, 192 if group == "palm" else 224, 56)
    )
    cam.ortho_scale = w / ppm
    s.camera.location = (
        0,
        -7,
        (h / 2 - (77 if group == "arc" and i >= 24 else 41)) / ppm,
    )
    s.render.resolution_x = w * 2
    s.render.resolution_y = h * 2
    s.render.filepath = str(dest / f"{group}{i:03}.png")
    b.ops.render.render(write_still=True)


def legs(B, j, boot):
    side = "R" if j < 0 else "L"
    hip = B["Pelvis"] @ V((0, j * 0.105, 0))
    ankle = boot.translation
    knee, end = bend(hip, ankle, V((1, j * 0.47, 0)), 0.445, 0.45)
    assert (end - ankle).length < 0.002, (j, hip, ankle, (hip - ankle).length)
    B["Thigh." + side] = link(hip, knee)
    B["Shin." + side] = link(knee, end)
    B["Boot." + side] = boot


def boot(j, x, z=0, pitch=0, yaw=0):
    pivot = V((0.231 if pitch >= 0 else -0.115, 0, -0.108))
    return (
        T((x, j * 0.135, 0.108 + z))
        @ Z(12 * j)
        @ T(pivot)
        @ Z(yaw)
        @ Y(pitch)
        @ T(-pivot)
    )


def lead_rise(B, tick):
    """Stage the combo lift in screen space before the two-hand catch.
    Directions are relative to the moving shoulder, not screen coordinates.
    Leave entry, wrist roll, and the support hand on the authored path.
    """
    # Upper arm, forearm, extra blade lag in degrees. Extend as the
    # forearm overtakes the elbow, then rejoin the original catch.
    keys = {
        1: ((0.22, -0.21, -0.084), (0.21, 0.303, -0.094), -5),
        2: ((0.27, -0.15, 0.070), (0.229, 0.156, -0.284), 0),
        3: ((0.27, -0.087, 0.147), (0.37, 0.02, -0.189), 5),
        4: ((0.252, -0.065, 0.191), (0.343, -0.018, -0.034), 3),
        5: ((0.235, -0.052, 0.210), (0.293, -0.023, 0.119), 1),
    }
    if tick not in keys:
        return
    upper, lower, lag = keys[tick]
    shoulder = B["Arm.R"].translation
    elbow = shoulder + 0.319 * V(upper).normalized()
    grip = B["Hand.R"]
    span = (grip.translation - B["Forearm.R"].translation).length
    wrist = elbow + span * V(lower).normalized()
    grip = T(wrist) @ Y(lag) @ grip.to_3x3().to_4x4()
    B["Hand.R"] = grip
    B["Arm.R"] = link(shoulder, elbow)
    B["Forearm.R"] = link(elbow, wrist)


def attack(hit, i):
    B = (
        pose(
            [
                0,
                2.25,
                4.25,
                5,
                5.5,
                6,
                6.75,
                7.5,
                8.25,
                9,
                9.75,
                10.5,
                11.25,
                12.25,
                13.5,
                14.75,
                16,
            ][i]
        )
        if hit == 1
        else follow(rise if hit == 2 else slam, i)
    )

    if hit == 2:
        lead_rise(B, i)

    def curve(*knots):
        return herm(i, knots)

    # Wind up over the rear leg. An advancing heel lands just before the freeze.
    if hit == 1:
        x = curve((0, 0), (1, -0.092), (3, 0.104), (6, 0.149), (10, 0.091), (16, 0))
        front = curve((0, 0.29), (1, 0.32), (3, 0.629), (11, 0.629), (16, 0.29))
        lift = curve((0, 0), (1, 0.105), (3, 0), (11, 0), (13, 0.063), (16, 0))
        pitch = curve((0, 0), (1, -16), (2, -9), (3, 0), (11, 0), (13, 13), (16, 0))
        heel = curve((0, 0), (1, 0), (2, 26), (3, 48), (6, 61), (10, 39), (15, 0))
        rear = -0.38
        bank = curve((0, 0), (1, 9), (3, -8), (6, -12), (12, 3), (16, 0))
    elif hit == 2:
        x = curve((0, 0.091), (2, 0.14), (4, 0.047), (8, -0.102), (10, -0.102), (16, 0))
        front = curve((0, 0.629), (5, 0.629), (9, 0.235), (16, 0.235))
        lift = curve((0, 0), (5, 0), (7, 0.146), (9, 0), (16, 0))
        pitch = curve((0, 0), (5, 0), (7, 23), (9, 0), (16, 0))
        heel = curve((0, 39), (3, 52), (5, 32), (8, 0))
        rear = -0.38
        bank = curve((0, -6), (2, -13), (6, 8), (10, 6), (16, 0))
    else:
        x = curve(
            (0, -0.102), (2, -0.122), (5, 0.083), (7, 0.166), (13, 0.107), (23, 0)
        )
        front = curve(
            (0, 0.235), (2, 0.286), (4, 0.67), (6, 0.743), (14, 0.743), (20, 0.29)
        )
        lift = curve(
            (0, 0), (3, 0.50), (5, 0.143), (6, 0), (14, 0), (17, 0.094), (20, 0)
        )
        pitch = curve((0, 0), (3, 17), (5, -18), (6, 0), (14, 0), (17, 16), (20, 0))
        heel = curve((0, 0), (3, 47), (6, 60), (8, 65), (15, 26), (19, 0))
        rear = curve((0, -0.38), (3, -0.44), (6, -0.38))
        bank = curve((0, 6), (3, 14), (6, -10), (9, -13), (18, 4), (23, 0))
    # Sink into contact, then drive up from the loaded knee before take-off.
    if hit == 1:
        dz = curve(
            (0, 0),
            (1, -0.078),
            (2, 0.012),
            (3, -0.039),
            (6, -0.081),
            (10, -0.055),
            (16, 0),
        )
    elif hit == 2:
        dz = curve(
            (0, -0.055), (1, -0.089), (3, -0.031), (6, 0.032), (9, 0.041), (16, 0)
        )
    else:
        dz = curve(
            (0, 0.037),
            (2, 0.066),
            (3, 0.099),
            (4, 0.061),
            (6, -0.108),
            (8, -0.059),
            (14, -0.046),
            (20, 0),
        )
    for bone in B.values():
        bone.translation.z += dz
        bone.translation.x += x
    B["Pelvis"] = B["Pelvis"] @ X(bank)
    legs(B, 1, boot(1, front, lift, pitch, -pitch * 0.5))
    legs(
        B,
        -1,
        boot(
            -1,
            rear,
            curve((0, 0), (3, 0.225), (6, 0)) if hit == 3 else 0,
            heel,
            heel * 0.48,
        ),
    )
    return B


if "attacks" in sys.argv:
    poses = [
        (hit, i, attack(hit, i))
        for hit, n in enumerate((17, 17, 24), 1)
        for i in range(n)
    ]
    # Check the final world pose, including vertical travel of the pelvis.
    lift = [B for hit, _, B in poses if hit == 2]
    elbow = [B["Forearm.R"].translation.z for B in lift]
    hand = [B["Hand.R"].translation.z for B in lift]
    tip = [(B["Hand.R"] @ V((0.793, 0, 0))).z for B in lift]
    assert elbow[0] < elbow[1] < elbow[2] < elbow[3]
    assert hand[1] < hand[0] and tip[2] < tip[1] < tip[0]
    assert elbow[2] - hand[2] > 0.25 and hand[3] < elbow[3] < hand[4]
    assert tip[3] > tip[2] + 0.6
    for hit, i, B in poses:
        print(
            "WEIGHT",
            hit,
            i,
            tuple(round(v, 3) for v in B["Pelvis"].translation),
            flush=True,
        )
        render(B, "palm" if hit == 1 else "followups", i + (17 if hit == 3 else 0))
if "moves" in sys.argv:
    from moves import move, alternate, COUNT

    for i in range(COUNT):
        render(move(i), "moves", i, not (32 <= i < 62 or i >= 78))
    for i in range(36):
        render(alternate(i), "arc", i)
