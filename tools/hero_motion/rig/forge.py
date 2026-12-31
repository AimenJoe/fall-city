"""Blender 4.3 / local +X faces right, -Y toward audience. One unit = one metre."""

import bpy as b, math as m, os, sys
from mathutils import Vector as V, Matrix as M
from math import sin, cos, pi, radians as rad
from pathlib import Path

out = Path.cwd()
b.ops.wm.read_factory_settings(use_empty=True)
s = b.context.scene
s.render.engine = "CYCLES"
s.cycles.samples = 9
s.cycles.use_denoising = False
s.cycles.max_bounces = 0
s.render.film_transparent = True
s.render.image_settings.color_mode = "RGBA"
s.render.resolution_x = s.render.resolution_y = 576
s.render.resolution_percentage = 100
s.view_settings.view_transform = "Standard"
s.render.fps = 60
s.frame_start = 1
s.frame_end = 65
s.render.use_persistent_data = True
s.render.filepath = "//png/"
b.context.preferences.filepaths.save_version = 0


def color(h):
    return tuple((n / 255) ** 2.2 for n in bytes.fromhex(h)) + (1.0,)


def mat(label, palette):
    a = b.data.materials.new(label)
    a.use_nodes = True
    nodes = a.node_tree.nodes
    nodes.clear()

    def new(typ, x):
        n = nodes.new("ShaderNode" + typ)
        n.location = (x, 0)
        return n

    geo = new("NewGeometry", -950)
    dot = new("VectorMath", -730)
    dot.operation = "DOT_PRODUCT"
    dot.inputs[1].default_value = (0.48, -0.38, 0.79)
    r = new("ValToRGB", -470)
    cr = r.color_ramp
    cr.interpolation = "CONSTANT"
    cr.elements.remove(cr.elements[1])
    for i, h in enumerate(palette.split()):
        e = cr.elements[0] if i == 0 else cr.elements.new([0, 0.12, 0.46, 0.84][i])
        e.color = color(h)
    emit = new("Emission", -80)
    target = new("OutputMaterial", 170)
    wire = a.node_tree.links.new
    wire(geo.outputs["Normal"], dot.inputs[0])
    wire(dot.outputs["Value"], r.inputs[0])
    wire(r.outputs[0], emit.inputs[0])
    wire(emit.outputs[0], target.inputs[0])
    a.diffuse_color = color(palette.split()[-2])
    return a


ink = mat("Carbon", "090a19 141122 201e30 39354a")
blue = mat("Twill", "111128 23213b 354263 526485")
navy = mat("Deep", "0d0e1e 16162d 232944 383f60")
red = mat("Vermilion", "661831 a52032 e83431 ff6946")
hide = mat("Leather", "211628 402333 724336 a36a46")
gold = mat("Brass", "673329 b56a32 f2b64c fff1a6")
ivory = mat("Enamel", "514354 957e80 e5d1ae fff6d9")
steel = mat("Steel", "35314a 717494 a4c9dc fffbe2")
lit = mat("Filament", "ffc544 fff9ab fffff0 ffffff")


def X(a):
    return M.Rotation(rad(a), 4, "X")


def Y(a):
    return M.Rotation(rad(a), 4, "Y")


def Z(a):
    return M.Rotation(rad(a), 4, "Z")


def T(p):
    return M.Translation(V(p))


def at(p, yaw=0, pitch=0, roll=0):
    return T(p) @ Z(yaw) @ Y(pitch) @ X(roll)


parts = []


def mesh(name, vs, fs, material, p=(0, 0, 0), rot=None):
    D = b.data.meshes.new(name)
    D.from_pydata(vs, [], fs)
    D.update()
    o = b.data.objects.new(name, D)
    s.collection.objects.link(o)
    D.materials.append(material)
    D.transform(T(p) @ (rot if rot is not None else M.Identity(4)))
    parts.append((o, bone))
    return o


def lathe(name, rows, material, p=(0, 0, 0), rot=None, n=24):
    vs = []
    fs = []
    for i, row in enumerate(rows):
        z, rx, ry, *shift = row
        for j in range(n):
            a = j * 2 * pi / n
            vs.append((rx * cos(a) + (shift[0] if shift else 0), ry * sin(a), z))
            if i:
                k = (i - 1) * n + j
                l = (i - 1) * n + (j + 1) % n
                fs.append((k, l, l + n, k + n))
    fs.extend([list(range(n))[::-1], list(range(len(vs) - n, len(vs)))])
    return mesh(name, vs, fs, material, p, rot)


def ball(p, r, c, rot=None):
    return lathe(
        "Oval",
        [
            (r[2] * sin(t), r[0] * cos(t), r[1] * cos(t))
            for t in [pi * (i / 14 - 0.5) * 0.995 for i in range(15)]
        ],
        c,
        p,
        rot,
    )


def band(p, r, h, c, rot=None):
    return lathe("Band", [(-h / 2, *r), (h / 2, *r)], c, p, rot)


def box(p, r, c, rot=None):
    x, y, z = r
    return mesh(
        "Panel",
        [
            (i * x, j * y, k * z)
            for k in (-1, 1)
            for i, j in [(-1, -1), (1, -1), (1, 1), (-1, 1)]
        ],
        [
            (0, 3, 2, 1),
            (4, 5, 6, 7),
            (0, 1, 5, 4),
            (1, 2, 6, 5),
            (2, 3, 7, 6),
            (3, 0, 4, 7),
        ],
        c,
        p,
        rot,
    )


def pin(p, r, c, side=1):
    band(p, (r, r), 0.022, c, X(90 * side))


bone = "Pelvis"
ball((0, 0, 0), (0.147, 0.197, 0.122), navy)
band((0, 0, 0.07), (0.17, 0.214), 0.082, hide)
band((0, 0, 0.107), (0.171, 0.216), 0.013, gold)
box((0.171, 0, 0.065), (0.024, 0.062, 0.044), gold)
box((0.198, 0, 0.065), (0.004, 0.039, 0.024), ink)
for side in (-1, 1):
    box((-0.044, side * 0.199, 0.049), (0.069, 0.037, 0.067), hide)
    box((-0.044, side * 0.233, 0.075), (0.074, 0.014, 0.031), gold)
# Split leather jacket tails and belt spool
for j in [-1, 1]:
    mesh(
        "Storm flap",
        [
            (0, j * 0.187, 0.038),
            (-0.143, j * 0.107, 0.053),
            (-0.422, j * 0.192, -0.17),
            (-0.242, j * 0.205, -0.149),
            (-0.133, j * 0.187, -0.164),
        ],
        [(0, 1, 2, 3, 4)],
        blue,
    )
    mesh(
        "Piping",
        [
            (-0.12, j * 0.201, -0.13),
            (-0.382, j * 0.193, -0.154),
            (-0.245, j * 0.214, -0.109),
        ],
        [(0, 1, 2)],
        ivory,
    )
    pin((-0.045, j * 0.241, 0.045), 0.058, gold, j)
    pin((-0.045, j * 0.254, 0.045), 0.031, ink, j)
bone = "Chest"
lathe(
    "Jacket",
    [
        (-0.012, 0.144, 0.182),
        (0.10, 0.137, 0.177),
        (0.285, 0.166, 0.214),
        (0.349, 0.14, 0.207),
        (0.41, 0.11, 0.115),
    ],
    blue,
)
for side in (-1, 1):
    box((0, side * 0.2, 0.27), (0.085, 0.019, 0.083), navy, Y(15))
    box((0, side * 0.22, 0.29), (0.074, 0.009, 0.012), gold, Y(15))
for i in range(13):
    t = i / 12
    box(
        (0.142 * sin(pi * t) ** 0.6 + 0.02, -0.179 + 0.37 * t, 0.025 + t * 0.341),
        (0.027, 0.031, 0.027),
        hide,
        X(42),
    )
box((0.18, 0.03, 0.221), (0.014, 0.043, 0.033), gold, X(42))
box((0.199, 0.03, 0.221), (0.006, 0.026, 0.018), hide, X(42))
for i in range(3):
    ball(
        (0.01 * (-1) ** i, 0, 0.378 + i * 0.037),
        (0.182 - i * 0.01, 0.209 - i * 0.01, 0.066),
        red,
        Y(-9 + 9 * i),
    )
bone = "Helm"
ball((0.006, 0, -0.019), (0.181, 0.162, 0.187), ink)
lathe(
    "Chin",
    [
        (-0.19, 0.084, 0.103, 0.032),
        (-0.15, 0.126, 0.139, 0.029),
        (-0.095, 0.161, 0.158, 0.023),
        (-0.068, 0.162, 0.165, 0.017),
    ],
    navy,
)
for j in (-1, 1):
    box((0.16, 0.069 * j, -0.042), (0.026, 0.068, 0.023), gold, Z(j * 24) @ X(j * 9))
    box((0.18, 0.078 * j, -0.042), (0.009, 0.058, 0.01), lit, Z(j * 24) @ X(j * 9))
    for k in range(3):
        box(
            (0.166 - 0.017 * k, j * (0.07 + k * 0.023), -0.116),
            (0.009, 0.006, 0.02),
            ink,
            Z(35 * j) @ Y(20),
        )
lathe(
    "Dome",
    [
        (0, 0.216, 0.202),
        (0.075, 0.207, 0.198),
        (0.138, 0.172, 0.167),
        (0.185, 0.119, 0.122),
        (0.207, 0.06, 0.064),
        (0.213, 0.009, 0.01),
    ],
    ivory,
)
for j in (-1, 1):
    for i in range(19):
        a = pi * (i + 0.5) / 19
        box(
            (0.210 * cos(a), 0.054 * j, 0.205 * sin(a)),
            (0.006, 0.014, 0.019),
            red,
            Y(-a * 180 / pi),
        )
ball((0.055, 0, 0.02), (0.245, 0.206, 0.023), ink, Y(5))
ball((0.063, 0, 0.032), (0.241, 0.211, 0.023), ivory, Y(5))
for j in (-1, 1):
    for c, r, d in [
        (ink, 0.086, 0.18),
        (gold, 0.074, 0.195),
        (hide, 0.051, 0.211),
        (gold, 0.029, 0.225),
    ]:
        pin((-0.052, j * d, -0.027), r, c, j)
    box((-0.102, j * 0.163, 0.05), (0.062, 0.014, 0.024), red)
for x, r, c in [(0.185, 0.065, ink), (0.211, 0.054, gold), (0.232, 0.043, lit)]:
    band((x, 0, 0.096), (r, r), 0.031, c, Y(90))
for side in ["R", "L"]:
    bone = "Thigh." + side
    lathe(
        "Breeches",
        [
            (-0.045, 0.08, 0.08),
            (0.044, 0.123, 0.117),
            (0.21, 0.115, 0.107),
            (0.35, 0.085, 0.082),
            (0.425, 0.076, 0.072),
        ],
        navy,
    )
    band((0, 0, 0.31), (0.106, 0.102), 0.04, hide)
    band((0, 0, 0.322), (0.108, 0.103), 0.012, gold)
    bone = "Shin." + side
    ball((0, 0, 0.01), (0.092, 0.086, 0.096), ink)
    ball((0, 0, -0.032), (0.098, 0.089, 0.064), blue)
    lathe(
        "Wraps",
        [(0.02, 0.082, 0.076), (0.16, 0.075, 0.072), (0.29, 0.067, 0.06)],
        ivory,
    )
    for i in range(3):
        band(
            (0, 0, 0.093 + 0.046 * i),
            (0.083 - 0.003 * i, 0.078 - 0.003 * i),
            0.009,
            hide,
            Y(13),
        )
    lathe(
        "Gaiter",
        [(0.213, 0.091, 0.092), (0.33, 0.077, 0.079), (0.46, 0.083, 0.079)],
        hide,
    )
    band((0, 0, 0.228), (0.094, 0.096), 0.035, gold)
    bone = "Boot." + side
    lathe(
        "Boot",
        [
            (-0.095, 0.165, 0.088, 0.057),
            (-0.053, 0.167, 0.09, 0.057),
            (-0.009, 0.157, 0.088, 0.05),
            (0.066, 0.083, 0.084),
        ],
        hide,
    )
    band((0.058, 0, -0.093), (0.173, 0.092), 0.029, ink)
    ball((0.166, 0, -0.046), (0.068, 0.081, 0.035), gold)
    bone = "Arm." + side
    ball((0, 0, 0.02), (0.101, 0.103, 0.112), blue)
    lathe(
        "Sleeve",
        [
            (0.036, 0.097, 0.097),
            (0.187, 0.084, 0.083),
            (0.269, 0.069, 0.065),
            (0.315, 0.065, 0.06),
        ],
        blue,
    )
    band((0, 0, 0.12), (0.099, 0.097), 0.021, ivory)
    lathe(
        "Shoulder cap",
        [
            (-0.061, 0.079, 0.079),
            (-0.032, 0.108, 0.108),
            (0.075, 0.117, 0.117),
            (0.088, 0.114, 0.114),
        ],
        navy,
    )
    band((0, 0, 0.083), (0.118, 0.118), 0.011, gold)
    bone = "Forearm." + side
    ball((0, 0, 0.008), (0.073, 0.074, 0.077), navy)
    lathe(
        "Vambrace",
        [(0.038, 0.091, 0.088), (0.115, 0.083, 0.081), (0.265, 0.058, 0.056)],
        hide,
    )
    for h, r in [(0.057, 0.095), (0.245, 0.066)]:
        band((0, 0, h), (r, r), 0.035, gold)
    if side == "R":
        lathe(
            "Glove cuff",
            [(0.248, 0.055, 0.055), (0.327, 0.051, 0.051), (0.393, 0.045, 0.045)],
            ink,
        )
    bone = "Hand." + side
    # Mirrored gloves. +X runs toward the guard on both hands.
    # The thumb crosses the index side of the curled fingers.
    mirror = 1 if side == "R" else -1
    ball((0, 0, 0), (0.078, 0.066, 0.065), ink)
    for i in range(4):
        ball(
            (-0.05 + 0.032 * i, -0.048, -0.012 * mirror),
            (0.019, 0.026, 0.045),
            navy,
            Y(-12 * mirror),
        )
    ball((-0.018, 0.047, 0), (0.057, 0.025, 0.046), hide)

    def pad(label, start, end, radius, material):
        a = V(start)
        b1 = V(end)
        a.z *= mirror
        b1.z *= mirror
        basis = (b1 - a).to_track_quat("Z", "Y").to_matrix().to_4x4()
        obj = ball(
            (a + b1) * 0.5,
            (radius, radius, (b1 - a).length * 0.5 + radius * 0.67),
            material,
            basis,
        )
        obj.name = "Thumb." + side + "." + label

    pad("base", (-0.014, 0.057, 0.018), (0.047, 0.05, 0.058), 0.029, hide)
    pad("joint", (0.047, 0.05, 0.058), (0.054, 0.003, 0.076), 0.026, gold)
    pad("tip", (0.054, 0.003, 0.076), (0.005, -0.061, 0.050), 0.024, hide)
blade_start = len(parts)
bone = "Hand.R"
band((0.047, 0, 0), (0.027, 0.027), 0.25, hide, Y(90))
ball((-0.078, 0, 0), (0.02, 0.023, 0.023), gold)
band((0.123, 0, 0), (0.098, 0.045), 0.031, gold, Y(90))
band((0.15, 0, 0), (0.064, 0.027), 0.04, ink, Y(90))
for j in (-1, 1):
    for k in (-1, 1):
        mesh(
            "Bevel",
            [
                (0.16, 0.026 * j, 0),
                (0.16, 0, 0.059 * k),
                (0.609, 0, 0.043 * k),
                (0.668, 0.011 * j, 0),
            ],
            [(0, 1, 2, 3)],
            ivory if k > 0 else gold,
        )
        mesh(
            "Point",
            [(0.609, 0, 0.043 * k), (0.668, 0.011 * j, 0), (0.793, 0, 0.014)],
            [(0, 1, 2)],
            lit if k > 0 else ivory,
        )
box((0.349, 0, 0.001), (0.186, 0.023, 0.009), gold)
weapon = [o for o, _ in parts[blade_start:]]


# Motion channels are sampled at quarter ticks for the slow review.
def herm(t, knots):
    i = next((i for i in range(len(knots) - 1) if t <= knots[i + 1][0]), len(knots) - 2)
    t0, a = knots[i]
    t1, c = knots[i + 1]
    dt = t1 - t0
    u = max(0, min(1, (t - t0) / dt))

    def tangent(j):
        if j == 0 or j + 1 >= len(knots):
            return 0
        l, h = knots[j - 1]
        q, v = knots[j]
        r, w = knots[j + 1]
        if (v - h) * (w - v) <= 0:
            return 0
        return (w - h) / (r - l)

    return (
        a
        + (c - a) * u * u * (3 - 2 * u)
        + dt * u * (1 - u) * ((1 - u) * tangent(i) - u * tangent(i + 1))
    )


def link(a, b):
    return T(a) @ (b - a).to_track_quat("Z", "Y").to_matrix().to_4x4()


def bend(a, c, pole, r1, r2):
    d = c - a
    n = d.normalized()
    d = min(d.length, r1 + r2 - 0.0001)
    x = (d * d + r1 * r1 - r2 * r2) / (2 * d)
    return (
        a
        + n * x
        + (pole - n * pole.dot(n)).normalized() * m.sqrt(max(0, r1 * r1 - x * x)),
        a + n * d,
    )


def pose(t):
    ch = lambda *k: herm(t, k)
    # 65 frames at 60 Hz. The pelvis leads into contact and brakes before
    # the ribcage, arm and sword. One continuous sweep, never a root spin.
    yaw = ch(
        (0, -18),
        (2.52, -63),
        (3.65, -43),
        (5, 37),
        (6.7, 84),
        (7.7, 89),
        (9.4, 69),
        (12.5, 3),
        (15.4, -18),
        (16, -18),
    )
    turn = ch(
        (0, -7), (1.98, -31), (3.75, 4), (5, 32), (6.15, 41), (8, 35), (12, 2), (15, -7)
    )
    shift = ch(
        (0, -0.03),
        (2.05, -0.149),
        (3.8, 0.006),
        (5, 0.164),
        (6.55, 0.254),
        (7.7, 0.241),
        (10, 0.142),
        (14, -0.021),
        (16, -0.03),
    )
    drop = ch(
        (0, 0.80),
        (2.43, 0.643),
        (4.26, 0.715),
        (5, 0.676),
        (6.86, 0.549),
        (8.1, 0.562),
        (11, 0.688),
        (14, 0.779),
        (16, 0.80),
    )
    lean = ch(
        (0, 9),
        (2.5, 22),
        (4, 31),
        (5, 42),
        (6.46, 46),
        (8.5, 35),
        (11.5, 16),
        (14.8, 9),
    )
    root = V((shift, 0, drop))
    chest = root + V((0, 0, 0.08))
    C = T(chest) @ Y(lean) @ Z(yaw)
    B = {"Pelvis": T(root) @ Z(turn), "Chest": C}
    B["Helm"] = at(C @ V((0.038, 0, 0.583)), yaw * 0.28 - 9, lean * 0.44)
    hand = ch(
        (0, -28),
        (2.84, -132),
        (3.6, -100),
        (4.47, -48),
        (5, -8),
        (6, 43),
        (7.64, 72),
        (9, 63),
        (11.8, 15),
        (14, -19),
        (16, -28),
    )
    blade = ch(
        (0, -14),
        (3, -158),
        (3.9, -118),
        (4.55, -58),
        (5, -4),
        (6, 54),
        (7, 85),
        (8.23, 97),
        (9.35, 88),
        (11.4, 43),
        (14, -11),
        (16, -14),
    )
    tilt = ch(
        (0, 31),
        (2.5, 1),
        (4.1, 0),
        (5.6, 0),
        (7.35, -7),
        (8.45, -4),
        (10, 19),
        (12.35, 46),
        (14, 39),
        (16, 31),
    )
    for suffix, j in [("R", -1), ("L", 1)]:
        hip = B["Pelvis"] @ V((0, 0.105 * j, 0))
        # The leading sole and rear toe stay fixed in world space. The heel
        # and hip pivot around the toe; no horizontal foot animation.
        heel = (
            ch(
                (0, 0),
                (2.2, 0),
                (4, 24),
                (5, 43),
                (6.35, 54),
                (9, 39),
                (12, 16),
                (14.8, 0),
            )
            if j < 0
            else 0
        )
        pivot = V((0.231, 0, -0.108))
        rest = T((j * 0.466, j * 0.135, 0.108)) @ Z(j * 12)
        foot = rest @ T(pivot) @ Z(heel * 0.36) @ Y(heel) @ T(-pivot)
        ankle = foot.translation
        knee, end = bend(hip, ankle, V((1, j * 0.56, 0)), 0.445, 0.45)
        assert (end - ankle).length < 0.001, (t, suffix, (hip - ankle).length)
        B["Thigh." + suffix] = link(hip, knee)
        B["Shin." + suffix] = link(knee, ankle)
        B["Boot." + suffix] = foot
        shoulder = C @ V((0, j * 0.204, 0.313))
        if j < 0:
            reach = ch(
                (0, 0.329),
                (2.85, 0.52),
                (4, 0.563),
                (5, 0.61),
                (6, 0.562),
                (7.6, 0.456),
                (9.4, 0.337),
                (11, 0.288),
                (14, 0.334),
                (16, 0.329),
            )
            target = shoulder + Z(hand) @ V((reach, 0, 0))
            target.z = ch(
                (0, 0.851),
                (2.5, 0.695),
                (4, 0.858),
                (5, 0.892),
                (6, 0.878),
                (8, 0.813),
                (10, 0.79),
                (13, 0.819),
                (16, 0.851),
            )
            elbow, wrist = bend(shoulder, target, V((-0.48, -0.42, -1)), 0.319, 0.322)
            # Keep the cuff on the original IK target. The knuckles sit
            # beyond it and rotate with the hilt as the cutting edge rolls.
            roll = ch(
                (0, 8),
                (2.8, 39),
                (4.35, 90),
                (6.4, 90),
                (7.8, 72),
                (9.7, 28),
                (12.6, 3),
                (16, 8),
            )
            grip = at(wrist, blade, tilt, roll)
            grip.translation += 0.083 * (
                wrist - elbow
            ).normalized() + grip.to_3x3() @ V((0.033, 0, 0))
            B["Hand.R"] = grip
        else:
            back = ch((0, 33), (2.2, 16), (5, 158), (7.1, 179), (11, 107), (16, 33))
            target = shoulder + Z(back) @ V((0.484, 0, -0.17))
            elbow, wrist = bend(shoulder, target, V((-0.42, 1, -1)), 0.319, 0.322)
            B["Hand.L"] = at(wrist, back, 12)
        B["Arm." + suffix] = link(shoulder, elbow)
        B["Forearm." + suffix] = link(elbow, wrist)
    for k in (0, 1):
        p = C @ V((-0.122, 0.045 * k, 0.426))
        for i in range(8):
            lag = t - 0.26 * i - 0.36 * k
            whip = herm(
                lag,
                [
                    (0, -7),
                    (2, -28),
                    (4, 1),
                    (6, 27),
                    (8, 12),
                    (11, -20),
                    (14, 0),
                    (16, -7),
                    (16, -7),
                ],
            )
            sweep = herm(
                lag, [(0, 4), (2.7, -29), (4, -9), (7, 46), (11, 12), (15, 4), (16, 4)]
            )
            Q = (
                T(p)
                @ Z(180 + sweep - 12 * k)
                @ Y(-whip + 18 * k + 10 * sin(i * 0.96 - lag * 0.73))
            )
            B[f"Ribbon{k}.{i}"] = Q
            p = Q @ V((0.154 - 0.02 * k, 0, 0))
    return B


B0 = pose(0.0)
rig = b.data.armatures.new("Courier")
actor = b.data.objects.new("Guide", rig)
s.collection.objects.link(actor)
b.context.view_layer.objects.active = actor
b.ops.object.mode_set(mode="EDIT")
for name, P in B0.items():
    joint = rig.edit_bones.new(name)
    joint.head = P.translation
    joint.tail = P @ V((0, 0.09, 0))
    joint.matrix = P
for name in B0:
    joint = rig.edit_bones[name]
    parent = None
    if name == "Chest" or name.startswith("Thigh"):
        parent = "Pelvis"
    elif name == "Helm" or name.startswith("Arm."):
        parent = "Chest"
    elif name.startswith("Ribbon"):
        parent = name[:-1] + str(int(name[-1]) - 1) if name[-1] != "0" else "Chest"
    elif "." in name:
        parent = {"Boot": "Shin", "Shin": "Thigh", "Forearm": "Arm", "Hand": "Forearm"}[
            name.split(".")[0]
        ] + name[-2:]
    if parent:
        joint.parent = rig.edit_bones[parent]
b.ops.object.mode_set(mode="OBJECT")
rig.display_type = "STICK"
for obj, name in parts:
    obj.parent = actor
    obj.parent_type = "BONE"
    obj.parent_bone = name
    obj.matrix_basis = T((0, -rig.bones[name].length, 0))
for k in range(2):
    vs = []
    faces = []
    for i in range(9):
        basis = B0[f"Ribbon{k}.{min(i,7)}"]
        h = (0.068 - 0.024 * k) * (1 - 0.38 * (i / 8) ** 3)
        for w in [-1, -0.78, 0.67, 1]:
            x = 0.154 - 0.02 * k if i == 8 else 0
            if i == 8:
                x += 0.053 * w
            vs.append(basis @ V((x, 0.016 * w * w, h * w)))
        if i:
            for j in range(3):
                r = 4 * (i - 1) + j
                faces.append((r, r + 1, r + 5, r + 4))
    cloth = mesh("Scarf", vs, faces, red)
    cloth.data.materials.append(ivory)
    cloth.data.materials.append(mat("Fold" + str(k), "441628 831629 b51627 ef4231"))
    for i, f in enumerate(cloth.data.polygons):
        f.material_index = 1 if i % 3 == 2 and i >= 18 else (2 if i % 3 == 0 else 0)
    for i in range(8):
        g = cloth.vertex_groups.new(name=f"Ribbon{k}.{i}")
        g.add(list(range(i * 4, (i + 1) * 4 if i < 7 else 36)), 1.0, "REPLACE")
    cloth.modifiers.new("Follow", "ARMATURE").object = actor
    cloth.modifiers.new("Silk", "SUBSURF").levels = 2


def bind(B):
    for name, P in B.items():
        pb = actor.pose.bones[name]
        parent = pb.parent
        rest = pb.bone.matrix_local
        if parent:
            rest = parent.bone.matrix_local.inverted() @ rest
            P = B[parent.name].inverted() @ P
        pb.matrix_basis = rest.inverted() @ P
