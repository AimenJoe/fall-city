"""Run from here with Blender 4.3, --python-exit-code 1 -P bake.py -- attacks or moves."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from followups import *
from scarf import flutter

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


# Both hands are busy overhead. The blade rides point down behind the ribs.
STOW = T((-0.19, -0.07, 0.36)) @ Y(101)
grips = [
    (o, o.parent_bone, o.matrix_parent_inverse.copy(), o.matrix_basis.copy())
    for o in weapon
]


def carry(B, armed):
    for obj, bone, inverse, basis in grips:
        obj.parent, obj.parent_type, obj.parent_bone = actor, "BONE", bone
        obj.matrix_parent_inverse, obj.matrix_basis = inverse, basis
    if not armed:
        b.context.view_layer.update()
        change = B["Chest"] @ STOW @ B["Hand.R"].inverted()
        for obj in weapon:
            place = change @ obj.matrix_world
            obj.parent = None
            obj.matrix_world = place


def cloth():
    """Where the two tails leave the collar in every cell, and where the painted tails
    of the combo run. World units from the soles, up is negative, then the lean of the
    chest in radians."""
    import math
    from moves import move, alternate, COUNT

    def spot(p):
        return [round(p.x * 42, 1), round(-p.z * 42, 1)]

    def neck(B):
        up = B["Chest"].to_3x3() @ V((0, 0, 1))
        lean = round(math.atan2(up.x, up.z), 2)
        return spot(B["Chest"] @ V((-0.122, 0.0225, 0.426))) + [lean]

    combo = [attack(1, i) for i in range(17)]
    combo += [attack(2, i) for i in range(17)] + [attack(3, i) for i in range(24)]
    return {
        "neck": [neck(move(i)) for i in range(COUNT)],
        "cutneck": [neck(alternate(i)) for i in range(51)],
        "comboneck": [neck(B) for B in combo],
        "tails": [
            [[spot(B[f"Ribbon{k}.{n}"].translation) for n in range(8)] for k in (0, 1)]
            for B in combo
        ],
    }


def render(B, group, i, armed=True):
    # The game hangs its own cloth from the collar. Only the combo sheets carry it.
    for name in ("Scarf", "Scarf.001"):
        b.data.objects[name].hide_render = group in ("moves", "arc")
    bind(B)
    carry(B, armed)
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
        (h / 2 - (77 if group == "arc" and (24 <= i < 36 or i >= 46) else 41)) / ppm,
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
    """Coil the ribcage under the helmet. Turn the cuff with the hilt.
    Local +X reaches the guard, +Z is the thumb side of the right glove.
    Release the offset before the support hand closes.
    """
    # Rib yaw, shoulder bank, upper arm, forearm and grip yaw/pitch/roll.
    keys = {
        1: (12, 8, (0.18, -0.24, -0.018), (0.32, -0.148, -0.061), (44, 26, 128)),
        2: (20, 6, (0.235, -0.19, 0.131), (0.22, -0.273, -0.264), (19, 36, 144)),
        3: (15, -7, (0.267, -0.115, 0.128), (0.296, -0.233, -0.148), (9, 8, 155)),
        4: (6, -13, (0.242, -0.084, 0.191), (0.275, -0.185, 0.013), (6, -28, 161)),
        5: (2, -6, (0.223, -0.063, 0.218), (0.245, -0.131, 0.131), (0, -54, 169)),
    }
    if tick not in keys:
        return
    yaw, bank, upper, lower, angles = keys[tick]
    C = B["Chest"]
    delta = C @ Z(yaw) @ X(bank) @ C.inverted()
    for name in ("Chest", "Arm.L", "Forearm.L", "Hand.L", "Arm.R"):
        B[name] = delta @ B[name]
    head = B["Helm"]
    head.translation = delta @ head.translation
    B["Helm"] = (
        T(head.translation) @ Z(0.28 * yaw) @ X(0.25 * bank) @ head.to_3x3().to_4x4()
    )
    shoulder = B["Arm.R"].translation
    elbow = shoulder + 0.319 * V(upper).normalized()
    grip = B["Hand.R"]
    span = (grip.translation - B["Forearm.R"].translation).length
    wrist = elbow + span * V(lower).normalized()
    grip = at(wrist, *angles)
    B["Hand.R"] = grip
    B["Arm.R"] = link(shoulder, elbow)
    B["Forearm.R"] = link(elbow, wrist)


def whip(B, hit, t):
    """Start the turn at the belt. Transfer it outwards across the chain."""

    def sample(points):
        return herm(t, points)

    def pivot(name, rotation, bones):
        p = B[name].translation
        change = T(p) @ rotation @ T(-p)
        for bone in bones:
            B[bone] = change @ B[bone]

    arms = ["Arm.R", "Forearm.R", "Hand.R", "Arm.L", "Forearm.L", "Hand.L"]
    torso = ["Chest", "Helm", *arms]
    if hit == 1:
        # Let the hilt lag in depth, then carry the blade across the waist.
        hips = sample([(0, 0), (1, 11), (2, 22), (3, 9), (5, -9), (9, -4), (11, 0)])
        ribs = sample([(0, 0), (1, -7), (2, 12), (3, 14), (5, 4), (8, -9), (11, 0)])
        arm = sample(
            [(0, 0), (1, 3), (2, -13), (3, -8), (4, 3), (6, 12), (9, -2), (11, 0)]
        )
        wrist = sample(
            [(0, 0), (1, -8), (2, -10), (3, -11), (4, 4), (6, 11), (8, 6), (11, 0)]
        )
        B["Pelvis"] @= Z(hips)
        pivot("Chest", Z(ribs), torso)
        pivot("Arm.R", Z(arm), arms[:3])
        pivot("Forearm.R", Z(-arm * 0.43), arms[1:3])
        pivot("Hand.R", Z(wrist), ["Hand.R"])
    elif hit == 2:
        # Rise off a compressed hip before the glove clears the elbow.
        hip = sample([(0, 0), (1, 10), (2, -10), (3, -18), (5, -8), (8, 5), (11, 0)])
        arch = sample([(0, 0), (1, 3), (2, 1), (3, -4), (4, -10), (6, -5), (9, 0)])
        B["Pelvis"] @= Z(hip)
        pivot("Chest", Y(arch), torso)
        lag = sample([(0, 0), (1, -6), (2, 1), (3, 6), (4, -3), (5, -3), (6, 0)])
        pivot("Hand.R", Y(lag), ["Hand.R"])
    else:
        # The leading hip drops while the blade is still high. Rotate both
        # gloves as a single handle. Refit each elbow to its own grip point.
        if t > 12:
            return
        hip = sample([(0, 0), (1, -6), (3, 17), (4, 21), (6, 2), (8, -7), (12, 0)])
        chest = sample(
            [(0, 0), (2, -4), (3, 3), (4, 10), (5, 8), (6, 0), (9, -3), (12, 0)]
        )
        lag = sample(
            [(0, 0), (2, -4), (3, -12), (4, -29), (5, -27), (6, 1), (7, 3), (9, 0)]
        )
        B["Pelvis"] @= Z(hip)
        pivot("Chest", Y(chest), torso)
        if lag:
            pivot("Hand.R", Y(lag), ["Hand.R", "Hand.L"])
            for side, j in [("R", -1), ("L", 1)]:
                a = B["Arm." + side].translation
                e = B["Forearm." + side].translation
                g = B["Hand." + side].translation
                elbow, end = bend(a, g, e - a, 0.319, 0.398)
                assert (end - g).length < 0.002, (t, side, (a - g).length)
                B["Arm." + side] = link(a, elbow)
                B["Forearm." + side] = link(elbow, g)


def attack(hit, i):
    B = (
        pose(
            [
                0,
                2.17,
                4.15,
                5,
                5.74,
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
    whip(B, hit, i)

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
    # The 11th pose hands off to the next cut. Keep the wave in phase
    # through that join, and let the cloth overshoot on recovery.
    clock = i + 11 * (hit - 1)
    drape = [
        [(0, 11), (2, 25), (5, -26), (9, -12), (11, 1), (14, 18), (16, 11)],
        [(0, 1), (2, -19), (6, 29), (10, 18), (11, 8), (14, -14), (16, 11)],
        [(0, 8), (3, 28), (6, -29), (9, -38), (14, 19), (19, 4), (23, 11)],
    ][hit - 1]
    wave = clock * 0.49
    recovery = max(0, (i - drape[-1][0] + 5) / 5)
    wave += (
        round((drape[-1][0] + 11 * (hit - 1)) * 0.49 / (2 * pi)) * 2 * pi - wave
    ) * recovery
    flutter(B, wave, herm(i, drape), 30)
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
    for B in lift[1:6]:
        grip = B["Hand.R"]
        axis = grip.to_3x3() @ V((1, 0, 0))
        arm = grip.translation - B["Forearm.R"].translation
        # This shot previously hid the pommel inside the cuff.
        assert axis.angle(arm) > rad(33)
        assert (grip.to_3x3() @ V((0, 0, 1))).z < -0.38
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
    import json
    from moves import move, alternate, tips, COUNT

    (dest / "tips.json").write_text(json.dumps(tips()))
    (dest / "cloth.json").write_text(json.dumps(cloth()))

    for i in range(COUNT):
        render(move(i), "moves", i, not (38 <= i < 62 or 78 <= i < 100 or 175 <= i < 183 or 192 <= i < 197))
    for i in range(51):
        render(alternate(i), "arc", i)
