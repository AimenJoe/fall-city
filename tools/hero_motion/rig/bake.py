"""Run from here with Blender 4.3, --python-exit-code 1 -P bake.py -- attacks or moves."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from followups import *
from combo import swing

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


def cloth(gait=False):
    """Where the two tails leave the collar in every cell. World units from the soles,
    up is negative, then the lean of the chest in radians."""
    import math
    from cuts import COUNT as CUTS
    from moves import direct as move, alternate, COUNT, AIMS, ROUND

    def spot(p):
        return [round(p.x * 42, 1), round(-p.z * 42, 1)]

    def neck(B):
        up = B["Chest"].to_3x3() @ V((0, 0, 1))
        lean = round(math.atan2(up.x, up.z), 2)
        return spot(B["Chest"] @ V((-0.122, 0.0225, 0.426))) + [lean]

    def grip(B, stowed=False):
        # Orthographic endpoints relative to the soles, in hundredths of a rig unit.
        hand = B["Chest"] @ STOW if stowed else B["Hand.R"]
        return [round(v * 100) for x in (0, 0.793)
                for p in [hand @ V((x, 0, 0))] for v in (p.x, -p.z)]

    def visor(B):
        # Visible brass brow and centre stripe, side camera in hundredths of a unit.
        h = B["Helm"]
        return [round(v * 100) for point in ((0,0,0), (0.30,0,0.01), (0,0,0.21))
                for p in [h @ V(point)] for v in (p.x, -p.z)]

    def veil(B, drawn=True):
        # Which parts of the brass an arm or the blade passes in front of, seen from the
        # side camera. Bits 0-7 run out along the brim, 8-11 up the stripe, 12 is the ear.
        h = B["Helm"]
        spots = [V((0.30 * (k + 0.5) / 8, 0, 0.01)) for k in range(8)]
        spots += [V((0, 0, 0.21 * (k + 0.5) / 4)) for k in range(4)] + [V((-0.093, 0, 0))]
        limbs = []
        for side in "RL":
            a, b, c = (B[n + side].translation for n in ("Arm.", "Forearm.", "Hand."))
            limbs += [(a, b, 0.075), (b, c, 0.075), (c, c + (c - b).normalized() * 0.08, 0.085)]
        if drawn:
            hand = B["Hand.R"]
            limbs.append((hand.translation, hand @ V((0.793, 0, 0)), 0.03))

        def hides(p, a, b, r):
            d, e = V((b.x - a.x, 0, b.z - a.z)), V((p.x - a.x, 0, p.z - a.z))
            t = max(0, min(1, e.dot(d) / max(d.dot(d), 1e-6)))
            q = a.lerp(b, t)
            return math.hypot(q.x - p.x, q.z - p.z) < r and q.y < p.y - 0.1

        return sum(any(hides(h @ p, *l) for l in limbs) << k for k, p in enumerate(spots))

    if gait:
        frames = [move(8 + n % 16, (n < 16, False)) for n in range(32)]
        return {key: [measure(B) for B in frames] for key, measure in
                (("neck", neck), ("brow", visor), ("grip", grip), ("veil", veil))}

    combo = [attack(1, i) for i in range(17)]
    combo += [attack(2, i) for i in range(17)] + [attack(3, i) for i in range(24)]
    return {
        "brow": [visor(move(i)) for i in range(COUNT)],
        "cutbrow": [visor(alternate(i)) for i in range(CUTS)],
        "combobrow": [visor(B) for B in combo],
        "veil": [veil(move(i), armed(i)) for i in range(COUNT)],
        "cutveil": [veil(alternate(i)) for i in range(CUTS)],
        "comboveil": [veil(B) for B in combo],
        "grip": [grip(move(i), not armed(i)) for i in range(COUNT)],
        "cutgrip": [grip(alternate(i)) for i in range(CUTS)],
        "combogrip": [grip(B) for B in combo],
        "neck": [neck(move(i)) for i in range(COUNT)],
        "cutneck": [neck(alternate(i)) for i in range(CUTS)],
        "comboneck": [neck(B) for B in combo],
        "glove": [spot(move(i)["Hand.R"].translation) for i in range(AIMS, ROUND)],
    }


def sweep():
    """The path of the sword tip through each ground cut and the first two in the air, eight points to a tick, from two
    ticks before the first live one to five after. World units from the soles, up is
    negative, then the depth. A flat cut is seen a little from above, so its near side dips."""

    from cuts import level, lifting

    poses = [lambda t, hit=hit: attack(hit, t) for hit in (1, 2, 3)] + [level, lifting]

    def spot(pose, t):
        tip = pose(t)["Hand.R"] @ V((0.793, 0, 0))
        dip = 0.24 * tip.y * tip.y if tip.y < 0 else 0
        return [v * 42 for v in (tip.x, -tip.z + dip, tip.y)]

    paths = []
    for hit, live in ((1, 3), (2, 3), (3, 6), (4, 3), (5, 3)):
        path = [spot(poses[hit - 1], live + n / 8) for n in range(-16, 41)]
        # The pose only bends at whole ticks. Round those corners off the light.
        for _ in range(0 if hit in (1, 4) else 6):
            path = [
                [(a + 2 * v + c) / 4 for a, v, c in zip(*path[max(0, n - 1) : n + 2])]
                if 0 < n < len(path) - 1
                else path[n]
                for n in range(len(path))
            ]
        paths.append([[round(v, 1) for v in at] for at in path])
    return paths


def render(B, group, i, armed=True):
    # The game hangs its own cloth from the collar.
    for name in ("Scarf", "Scarf.001"):
        b.data.objects[name].hide_render = True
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
        if group in ("moves", "empty", "gait")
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


def whip(B, t):
    """Start the turn at the belt. Transfer it outwards across the chain."""

    def pivot(name, rotation, bones):
        p = B[name].translation
        change = T(p) @ rotation @ T(-p)
        for bone in bones:
            B[bone] = change @ B[bone]

    arms = ["Arm.R", "Forearm.R", "Hand.R", "Arm.L", "Forearm.L", "Hand.L"]
    torso = ["Chest", "Helm", *arms]
    # The leading hip drops while the blade is still high. Rotate both
    # gloves as a single handle. Refit each elbow to its own grip point.
    if t > 12:
        return
    hip = herm(t, [(0, 0), (1, -6), (3, 17), (4, 21), (6, 2), (8, -7), (12, 0)])
    chest = herm(
        t, [(0, 0), (2, -4), (3, 3), (4, 10), (5, 8), (6, 0), (9, -3), (12, 0)]
    )
    lag = herm(
        t, [(0, 0), (2, -4), (3, -12), (4, -29), (5, -27), (6, 1), (7, 3), (9, 0)]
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


CATCH = 3


def attack(hit, i):
    if hit == 1:
        from final_first_cut_pose import authored
        return authored(i, original_attack, legs)
    return original_attack(hit, i)


def original_attack(hit, i):
    # combo.py carries the phrase until both gloves are on the hilt.
    keyed = hit < 3 or i < CATCH
    if keyed:
        B = swing(hit, i)
    else:
        B = follow(slam, i)
        whip(B, i)

    def curve(*knots):
        return herm(i, knots)

    # Wind up over the rear leg. An advancing heel lands just before the freeze.
    if hit == 1:
        front = curve((0, 0.29), (1, 0.32), (3, 0.629), (11, 0.629), (16, 0.29))
        lift = curve((0, 0), (1, 0.105), (3, 0), (11, 0), (13, 0.063), (16, 0))
        pitch = curve((0, 0), (1, -16), (2, -9), (3, 0), (11, 0), (13, 13), (16, 0))
        heel = curve((0, 0), (1, 0), (2, 26), (3, 48), (6, 61), (10, 39), (15, 0))
        rear = -0.38
    elif hit == 2:
        front = curve((0, 0.629), (5, 0.629), (9, 0.235), (16, 0.235))
        lift = curve((0, 0), (5, 0), (7, 0.146), (9, 0), (16, 0))
        pitch = curve((0, 0), (5, 0), (7, 23), (9, 0), (16, 0))
        heel = curve((0, 39), (3, 52), (5, 32), (8, 0))
        rear = -0.38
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
    if not keyed:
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
    def edge(B, x):
        return B["Hand.R"] @ V((x, 0, 0))

    def facing(B, axis):
        return B["Hand.R"].to_3x3() @ V(axis)

    cut, lift, drop = [[B for hit, _, B in poses if hit == n] for n in (1, 2, 3)]
    # City samples these four poses during sword contact. The baked pixel
    # at the outer edge can round to the next pixel at the 0.76 scale.
    for i in (3, 4, 6, 7):
        tip = edge(cut[i], 0.793) * (56 * 0.76)
        assert 15 <= round(tip.x) <= 67 and 3 <= tip.z <= 59
    # The earliest buffered second strike leaves from P9, before P11.
    for length in (0., 0.793):
        assert (edge(cut[9], length) - edge(lift[0], length)).length * (56 * 0.76) < 1.1
    # The next cut leaves from the exact pose the last one reached.
    for last, first in [(cut[11], lift[0]), (lift[11], drop[0])]:
        for name in ("Chest", "Hand.R", "Hand.L", "Forearm.R"):
            assert (last[name].translation - first[name].translation).length < 0.002
        assert facing(last, (1, 0, 0)).angle(facing(first, (1, 0, 0))) < 0.002
    # The cuff turns over through thumb-up, never through thumb-down.
    assert facing(lift[0], (0, 0, 1)).z > 0.8 and facing(lift[1], (0, 0, 1)).z > 0.5
    assert facing(lift[3], (0, 1, 0)).z < -0.2
    # Elbow opens the rise, the glove passes it, the tip arrives last.
    elbow = [B["Forearm.R"].translation.z for B in lift]
    hand = [B["Hand.R"].translation.z for B in lift]
    tip = [edge(B, 0.793).z for B in lift]
    assert elbow[0] < elbow[1] < elbow[2] and elbow[2] - hand[2] > 0.2
    assert tip[2] < tip[1] < tip[0] and tip[3] < hand[3] and tip[4] > hand[4] + 0.6
    assert edge(lift[3], 0.793).x > 1.8
    for B in lift[1:4]:
        axis = facing(B, (1, 0, 0))
        arm = B["Hand.R"].translation - B["Forearm.R"].translation
        assert axis.angle(arm) > rad(28)
    import json

    (dest / "sweep.json").write_text(json.dumps(sweep()))
    for hit, i, B in poses:
        print(
            "WEIGHT",
            hit,
            i,
            tuple(round(v, 3) for v in B["Pelvis"].translation),
            flush=True,
        )
        render(B, "palm" if hit == 1 else "followups", i + (17 if hit == 3 else 0))
def armed(i):
    return not (38 <= i < 62 or 78 <= i < 100 or 175 <= i < 183 or 192 <= i < 197 or 205 <= i < 214)


if "gait-anchors" in sys.argv or "gait" in sys.argv:
    import json
    (dest / "gait.json").write_text(json.dumps(cloth(gait=True)))

if "gait" in sys.argv:
    from moves import move

    for n in range(64):
        bare = n >= 32
        for obj in weapon:
            obj.hide_render = bare
        render(move(8 + n % 16, (n % 32 < 16, bare)), "gait", n)
    for obj in weapon:
        obj.hide_render = False

# The clerk before the report has no sword yet.
if "empty" in sys.argv:
    from moves import move
    from empty import CELLS

    for obj in weapon:
        obj.hide_render = True
    for i in CELLS:
        render(move(i), "empty", i)

if "anchors" in sys.argv:
    import json
    (dest / "cloth.json").write_text(json.dumps(cloth()))

if "moves" in sys.argv:
    import json
    from cuts import COUNT as CUTS
    from moves import direct as move, alternate, tips, COUNT

    (dest / "tips.json").write_text(json.dumps(tips()))
    (dest / "cloth.json").write_text(json.dumps(cloth()))

    for i in range(COUNT):
        render(move(i), "moves", i, armed(i))
    for i in range(CUTS):
        render(alternate(i), "arc", i)
