# Small forest ranger, side view, facing right. Ground line: y = 440.
canvas(400, 480)

# ---------- colours ----------
g_dark = "#173a2c"
g_mid = "#2c6b48"
g_light = "#5da661"
g_rim = "#a9cf6f"
lining = "#10261f"
skin = "#f3c29b"
skin_d = "#cf8462"
hair = "#b5512a"
hair_d = "#742c1c"
leather = "#7d4a2b"
leather_d = "#43241a"
leather_l = "#b97a45"
cloth = "#d9c08d"
cloth_d = "#9a7747"
pants = "#5b5a4a"
pants_d = "#34362f"
gold = "#f0c75a"

# ---------- skeleton ----------
bone("body", (198, 316), (200, 226))
bone("head", (204, 222), (212, 110), parent="body")
bone("tip", (150, 128), (112, 160), parent="head")

bone("cape1", (184, 234), (166, 274), parent="body")
bone("cape2", (166, 274), (152, 314), parent="cape1")
bone("cape3", (152, 314), (142, 352), parent="cape2")
bone("cape4", (142, 352), (134, 388), parent="cape3")

hipn = (193, 316)
hipf = (206, 316)
def legbones(s, h) = {
  bone("thigh" + s, h, h + (10, 53), parent="body")
  bone("shin" + s, h + (10, 53), h + (0, 106), parent="thigh" + s)
  bone("foot" + s, h + (0, 106), h + (26, 118))   # no parent: the ground leads the foot, the leg follows by ik
}
legbones("N", hipn)
legbones("F", hipf)

def armbones(s, a) = {
  bone("upper" + s, a, a + (-6, 40), parent="body")
  bone("fore" + s, a + (-6, 40), a + (4, 78), parent="upper" + s)
}
armbones("N", (192, 242))
armbones("F", (216, 242))

# ---------- cape ----------
capebones = ["body", "cape1", "cape2", "cape3", "cape4"]
curve([(188, 228), (214, 250), (212, 310), (204, 376), (176, 392), (140, 388), (150, 330), (166, 270)], closed=true)
  | fill(linear(90, ["#1b4031", lining]))
  | bind(capebones) | draw("cape lining")

# ---------- legs ----------
def leg(s, h, far) = {
  x = h[0]; y = h[1]
  dim = "#0b1a2070" if far else "#0000"
  trousers = curve([(x - 17, y - 8), (x - 14, y + 26), (x - 3, y + 54), (x - 9, y + 78), (x + 10, y + 80), (x + 20, y + 52), (x + 19, y + 22), (x + 17, y - 8)], closed=true)
    | fill(linear(0, [pants_d, pants, "#7d7b62"]))
    | shade(linear(90, ["#0006", "#0000", "#0000", "#0005"]))
    | shade(dim)
    | bind(["thigh" + s, "shin" + s])
  shaft = curve([(x - 12, y + 66), (x + 2, y + 69), (x + 16, y + 66), (x + 12, y + 90), (x + 12, y + 110), (x - 11, y + 112), (x - 12, y + 90)], closed=true)
    | fill(linear(0, [leather_d, leather, leather_l]))
    | shade(dim)
    | bind(["shin" + s, "foot" + s])
  cuff = rect(x - 15, y + 62, 34, 13, round=6)
    | fill(linear(0, [leather, leather_l, "#d9a067"])) | shade(dim) | bind("shin" + s)
  shoe = curve([(x - 12, y + 100), (x + 2, y + 95), (x + 13, y + 102), (x + 28, y + 109), (x + 33, y + 118), (x + 28, y + 123), (x + 6, y + 122), (x - 13, y + 123), (x - 14, y + 112)], closed=true)
    | fill(linear(90, [leather_l, leather, leather_d])) | shade(dim) | bind("foot" + s)
  sole = curve([(x - 14, y + 121), (x + 8, y + 122), (x + 31, y + 120)])
    | stroke("#23130f", 5) | bind("foot" + s)
  group(trousers, shaft, sole, shoe, cuff)
}

def arm(s, a, far) = {
  x = a[0]; y = a[1]
  dim = "#0b1a2070" if far else "#0000"
  sleeve = curve([(x - 13, y - 6), (x - 17, y + 20), (x - 15, y + 42), (x - 9, y + 60), (x + 9, y + 58), (x + 5, y + 38), (x + 10, y + 16), (x + 12, y - 6)], closed=true)
    | fill(linear(0, [cloth_d, cloth, "#f0dcae"]))
    | shade(dim) | bind(["upper" + s, "fore" + s])
  hand = group(ellipse(x + 5, y + 82, 10, 11) | fill(radial([skin, skin, skin_d])),
    curve([(x + 9, y + 75), (x + 14, y + 81), (x + 12, y + 87)]) | brush(skin, 7, start=0.2, end=0.6)) | shade(dim) | bind("fore" + s)
  glove = curve([(x - 12, y + 50), (x + 9, y + 47), (x + 13, y + 73), (x - 3, y + 77)], closed=true)
    | fill(linear(0, [leather_d, leather, leather_l])) | shade(dim) | bind("fore" + s)
  group(sleeve, hand, glove)
}

arm("F", (216, 242), true) | draw("far arm")
leg("F", hipf, true) | draw("far leg")
leg("N", hipn, false) | draw("near leg")

# ---------- torso ----------
tunic = curve([(182, 226), (174, 262), (178, 296), (168, 340), (198, 347), (232, 338), (223, 296), (228, 262), (218, 226)], closed=true)
group(
  tunic | fill(linear(0, ["#6f5a35", "#a98a52", "#cfb277"]))
    | shade(linear(90, ["#0007", "#0000", "#0000", "#0004"]))
    | inside(group(
        curve([(188, 306), (184, 326), (180, 346)]) | brush("#3a2a18", 5),
        curve([(206, 306), (208, 326), (206, 348)]) | brush("#3a2a18", 5)) | blur(1.5) | opacity(0.6), "multiply"),
  curve([(176, 294), (200, 300), (225, 294)]) | stroke(leather_d, 12),
  curve([(177, 292), (200, 298), (225, 292)]) | stroke(leather_l, 2),
  rect(205, 288, 14, 16, round=3) | stroke(gold, 3),
  rect(180, 298, 20, 21, round=6) | fill(linear(90, [leather_l, leather_d])),
  curve([(180, 304), (190, 311), (200, 304)]) | stroke(leather_d, 2)
) | bind("body") | draw("tunic")

# ---------- cape, outer side ----------
cape = curve([(196, 226), (200, 246), (190, 290), (184, 340), (180, 390), (164, 385), (150, 396), (134, 387), (118, 392), (128, 350), (142, 306), (158, 262), (174, 232)], closed=true)
folds = group(
  curve([(184, 244), (166, 300), (150, 394)]) | brush("#04150f", 11, start=1, end=0.2),
  curve([(192, 250), (180, 310), (170, 390)]) | brush("#04150f", 9, start=1, end=0.2),
  curve([(172, 246), (148, 310), (130, 390)]) | brush("#04150f", 7, start=1, end=0.2)) | blur(3) | opacity(0.7)
lights = group(
  curve([(176, 248), (158, 306), (141, 384)]) | brush(g_rim, 7),
  curve([(190, 262), (174, 318), (162, 380)]) | brush(g_rim, 5)) | blur(2.5) | opacity(0.45)
cape | fill(linear((130, 300), (200, 320), [g_mid, g_light, g_mid]))
  | shade(linear(90, ["#0008", "#0000", "#0000", "#0a201866"]))
  | inside(folds, "multiply") | inside(lights, "screen")
  | bind(capebones) | draw("cape")

# quiver on the back
def arrow(x, y) = group(
  curve([(x, y), (x + 24, y + 44)]) | stroke("#8a5a33", 3),
  poly([(x - 5, y + 2), (x + 1, y - 7), (x + 11, y + 11), (x + 5, y + 14)]) | fill(linear(0, ["#c8402f", "#f08a55"])),
  poly([(x + 1, y - 7), (x + 8, y - 5), (x + 15, y + 8), (x + 11, y + 11)]) | fill("#f7dfb0")
)
group(
  arrow(137, 210), arrow(149, 203), arrow(130, 222),
  curve([(142, 246), (166, 233), (194, 288), (190, 300), (178, 304), (168, 298)], closed=true)
    | fill(linear((150, 275), (182, 258), [leather_d, leather, leather_l]))
    | shade(linear(90, ["#0000", "#0000", "#0006"])),
  curve([(141, 247), (155, 243), (167, 233)]) | stroke(leather_l, 7),
  curve([(166, 291), (178, 288), (189, 280)]) | stroke(leather_l, 5)
) | bind("body") | draw("quiver")

arm("N", (192, 242), false) | draw("near arm")

# ---------- capelet over the shoulders ----------
capelet = curve([(178, 214), (164, 236), (160, 264), (176, 270), (196, 264), (212, 270), (230, 258), (232, 236), (220, 214)], closed=true)
group(
  capelet | fill(linear(0, [g_dark, g_mid, g_light]))
    | shade(linear(90, ["#0009", "#0000", "#0000"]))
    | inside(group(
        curve([(192, 222), (182, 246), (178, 268)]) | brush("#04150f", 7),
        curve([(208, 222), (208, 246), (212, 268)]) | brush("#04150f", 7)) | blur(2) | opacity(0.6), "multiply"),
  curve([(160, 264), (176, 270), (196, 264), (212, 270), (230, 258)]) | stroke(g_rim, 2.5)
) | bind("body") | draw("capelet")

# ---------- head ----------
blink = keys([(0, 1), (1.2, 1), (1.27, 0.08), (1.32, 0.08), (1.42, 1), (2, 1)])
glint = keys([(0, 1), (1.2, 1), (1.24, 0), (1.35, 0), (1.42, 1), (2, 1)])
opening = ellipse(237, 164, 37, 47) | rot(-6)
hood = curve([(222, 100), (182, 104), (146, 124), (108, 162), (142, 164), (152, 194), (174, 222), (212, 230), (248, 218), (268, 180), (266, 136), (248, 108)], closed=true)
def eye(x, y, w, h) = group(
  ellipse(x, y, w, h) | fill(linear(90, ["#1b120f", "#3b5a2c", "#8fbf4d"])),
  ellipse(x + 1, y + 1, w * 0.5, h * 0.6) | fill("#120c0b"),
  circle(x + 2.5, y - h * 0.4, 2.6) | fill("white") | opacity(glint),
  curve([(x - w - 3, y - h + 3), (x, y - h - 2), (x + w + 2, y - h + 3)]) | brush("#2a1512", 4, start=1, end=0.6)
) | scale(1, blink)

hoodart = hood | fill(radial((214, 130), 120, [g_light, g_mid, g_dark]))
  | inside(group(
      curve([(200, 112), (170, 150), (180, 214)]) | brush("#04150f", 12),
      curve([(150, 130), (132, 146), (112, 160)]) | brush("#04150f", 8)) | blur(4) | opacity(0.6), "multiply")
  | inside(curve([(226, 106), (186, 112), (152, 132)]) | brush(g_rim, 10) | blur(4) | opacity(0.6), "screen")

face = group(
  opening | fill(lining),
  group(
    ellipse(243, 170, 36, 40) | fill(radial((254, 164), 52, ["#ffdcb9", skin, "#e09a72"])),
    ellipse(236, 188, 9, 6) | fill("#e8674c") | blur(4) | opacity(0.55),
    curve([(270, 170), (277, 179), (270, 183)]) | brush(skin_d, 3),
    eye(238, 170, 7, 11), eye(262, 170, 5.5, 10.5),
    curve([(228, 153), (237, 149), (246, 152)]) | brush(hair_d, 4.5),
    curve([(257, 151), (263, 149), (269, 152)]) | brush(hair_d, 4),
    curve([(245, 194), (253, 198), (262, 193)]) | brush("#8c3b2c", 3.5),
    curve([(206, 120), (246, 112), (278, 136), (266, 146), (256, 134), (246, 150), (236, 138), (222, 160), (214, 176), (204, 160)], closed=true)
      | fill(linear(90, [hair_d, hair, "#df7c3c"]))
  ) | clip_to(opening | fill("#fff"))
    | inside(opening | stroke("#1a0d10", 16) | blur(6) | opacity(0.7), "multiply"),
  opening | stroke(g_dark, 9),
  opening | stroke(linear(90, [g_rim, g_light, g_mid]), 5)
)
group(hoodart | bind(["head", "tip"]), face | bind("head")) | draw("head")

group(
  circle(222, 232, 8) | fill(radial([gold, "#b27a25"])),
  curve([(217, 236), (222, 231), (227, 227)]) | brush("#fff3b8", 2)
) | bind("body") | draw("brooch")

# ================= movement =================
# The sole is described on the ground, the ankle follows from it.
def turn(p, c, a) = {
  dx = p[0] - c[0]; dy = p[1] - c[1]; k = cos(rad(a)); s = sin(rad(a))
  (c[0] + dx * k - dy * s, c[1] + dx * s + dy * k)
}
stance = 0.58     # share of the cycle with ground contact
reach = 38        # half a step in pixels
def ease(u) = { c = clamp(u, 0, 1); c * c * (3 - 2 * c) }

def ground(x, a) = {   # ankle for a sole turned by a, rolling on heel or ball
  pivot = (x - 12, 440) if a < 0 else (x + 17, 440)
  turn((x, 422), pivot, a)
}
def foot_angle(p) = -20 * (1 - ease(p / 0.09)) + 42 * ease((p - 0.34) / 0.24)
def ankle_at(p) = {
  off = ground(-reach, 42); on = ground(reach, -20)
  v = -2 * reach / stance * (1 - stance)
  u = (p - stance) / (1 - stance)
  u2 = u * u; u3 = u2 * u
  swing = ((2 * u3 - 3 * u2 + 1) * off[0] + (u3 - 2 * u2 + u) * v + (3 * u2 - 2 * u3) * on[0] + (u3 - u2) * v,
    lerp(off[1], on[1], ease(u)) - 9 * sin(pi * clamp(u, 0, 1)))
  ground(reach - 2 * reach * p / stance, foot_angle(p)) if p < stance else swing
}
def angle_at(p) = foot_angle(p) if p < stance else lerp(42, -20, ease((p - stance) / (1 - stance) * 1.1))

steps = 48
def walkfoot(s, x, rest, shift) = {
  ankles = [(i / steps, ankle_at((i / steps + shift) % 1) + (x, 0)) for i in range(steps + 1)]
  move = [(q[0], q[1] - rest) for q in ankles]
  turns = [(i / steps, angle_at((i / steps + shift) % 1)) for i in range(steps + 1)]
  ik(["thigh" + s, "shin" + s], keys(ankles, ease="linear"), bend=1)
  pose("foot" + s, x=keys([(q[0], q[1][0]) for q in move], ease="linear"), y=keys([(q[0], q[1][1]) for q in move], ease="linear"), rot=keys(turns, ease="linear"))
}

clip("idle", 2)
pose("body", y=sine(0, 2.5), rot=sine(-0.5, 1))
pose("body", scale_x=sine(1, 1.012))
pose("head", rot=sine(1, -1.5, phase=0.9))
pose("tip", rot=sine(-3, 4, phase=0.8))
pose(["upperN", "upperF"], rot=sine(1, 4, phase=0.9))
pose(["foreN", "foreF"], rot=sine(-8, -13, phase=0.85))
ik(["thighN", "shinN"], hipn + (0, 106), bend=1)
ik(["thighF", "shinF"], hipf + (0, 106), bend=1)
chain(["cape1", "cape2", "cape3", "cape4"], wind=(-2, 0), gust=0.8)

clip("walk", 1)
pose("body", y=sine(5, 1, cycles=2, phase=0.92), rot=sine(3, 5, cycles=2))
pose("head", rot=sine(-3, -5, cycles=2, phase=0.85))
pose("tip", rot=sine(-9, 9, cycles=2, phase=0.7))
pose("upperN", rot=sine(30, -24))
pose("upperF", rot=sine(-24, 30))
pose("foreN", rot=sine(-12, -40, phase=0.95))
pose("foreF", rot=sine(-40, -12, phase=0.95))
walkfoot("N", 197, hipn + (0, 106), 0)
walkfoot("F", 209, hipf + (0, 106), 0.5)
chain(["cape1", "cape2", "cape3", "cape4"], wind=(-7,0), gust=1, gusts=2, stiffness=130, damping=4, inertia=4, soften=0.6)
