# A witch with white hair. Front view, everything bends with a few bones.
# The eyes lie on the upper line of the golden section, the brooch on the lower one (see --guide golden).
canvas(900, 1404, linear(90, ["#0b2219", "#1d4a36", "#123125", "#07140e"]))

ink = "#081d13"
moss = "#2f7a50"
gold = "#c4e27a"
light = "#a8ff7a"

def soft(x, y, rx, ry, color, r) = ellipse(x, y, rx, ry) | fill(color) | blur(r)
def both(shape) = group(shape, shape | mirror(450))

# ---- Bones, placed on the finished drawing
bone("chest", (450, 1190), (450, 800))
bone("neck", (450, 800), (450, 660), parent="chest")
bone("head", (450, 660), (450, 420), parent="neck")
bone("hat", (450, 420), (470, 250), parent="head")
bone("tip", (470, 250), (650, 140), parent="hat")
bone("L1", (330, 520), (282, 680), parent="head")
bone("L2", (282, 680), (270, 830), parent="L1")
bone("L3", (270, 830), (262, 980), parent="L2")
bone("L4", (262, 980), (240, 1140), parent="L3")
bone("R1", (570, 520), (618, 680), parent="head")
bone("R2", (618, 680), (630, 830), parent="R1")
bone("R3", (630, 830), (638, 980), parent="R2")
bone("R4", (638, 980), (660, 1140), parent="R3")

# ---- Night: moon, trees, mist
group(
  circle(655, 250, 168) | fill(radial((620, 215), 230, ["#f3ffd9", "#d5efb4", "#a9d597"]))
    | inside([circle(655 + rand(i, -150, 150), 250 + rand(i + 50, -150, 150), rand(i + 99, 6, 30))
              | fill(fade("#6ca06c", rand(i + 7, 0.06, 0.2))) for i in range(40)])
) | glow(120, "#8fd19a", 0.7) | draw("moon")

def branch(p, a, l, w, n, s) = {
  q = polar(p, l, a)
  m = polar(p, l * 0.5, a + rand(s, -22, 22))
  twig = curve([p, m, q]) | brush(ink, w, start=0, end=1 if n == 0 else 0.4)
  group(twig) if n == 0 else group(twig,
    branch(q, a + rand(s + 1, 12, 40), l * rand(s + 2, 0.6, 0.8), w * 0.6, n - 1, s * 2.1 + 3),
    branch(q, a - rand(s + 4, 12, 40), l * rand(s + 5, 0.6, 0.8), w * 0.6, n - 1, s * 2.3 + 5),
    branch(m, a + rand(s + 6, -60, 60), l * 0.5, w * 0.45, max(n - 2, 0), s * 1.7 + 8))
}
def tree(x, w, color) = path("M" + (x - w) + " 1414 C" + (x - w * 0.4) + " 800 " + (x - w * 0.7) + " 400 " + (x - w * 0.42) + " -10 L" + (x + w * 0.42) + " -10 C" + (x + w * 0.3) + " 400 " + (x + w * 0.8) + " 800 " + (x + w * 1.1) + " 1414 Z") | fill(color)
[tree(x, rand(x, 12, 22), "#1c4634") for x in (175, 300, 560, 790)] | blur(2) | draw("far trees")
[soft(rand(i, 0, 900), rand(i + 20, 560, 1150), rand(i + 40, 200, 340), 45, "#7fc79a26", 30)
  | move(sine(-25, 25, phase=rand(i + 9)), 0) for i in range(9)] | draw("mist")
group(
  tree(48, 46, ink), tree(866, 50, ink),
  [branch((62, 130 + i * 150), rand(i + 3, -50, -10), 95, 13, 4, i * 11 + 2) for i in range(4)],
  [branch((850, 90 + i * 130), 180 + rand(i + 5, 5, 50), 95, 14, 4, i * 13 + 71) for i in range(5)]
) | draw("near trees")

# ---- Hair behind the head
strands([(400, 440), (380, 560), (380, 760), (400, 940)], [(330, 440), (270, 560), (250, 760), (270, 960)],
        count=500, colors=["#1c3a2c", "#48695a", "#7d9c8a"], locks=6, seed=4, sway=30)
  | bind(["head", "L1", "L2", "L3"]) | draw("hair back left")
strands([(500, 440), (520, 560), (520, 760), (500, 940)], [(570, 440), (630, 560), (650, 760), (630, 960)],
        count=500, colors=["#1c3a2c", "#48695a", "#7d9c8a"], locks=6, seed=5, sway=36)
  | bind(["head", "R1", "R2", "R3"]) | draw("hair back right")

# ---- Neck
path("M404 600 C408 680 404 716 366 744 L450 870 L536 744 C498 716 494 680 498 600 Z")
  | fill(linear((360, 0), (560, 0), ["#a9cf92", "#b9da9f", "#7fb07c"]))
  | inside(soft(450, 660, 62, 52, "#0d3323", 26))
  | inside([curve([(450 + s * 40, 690), (450 + s * 26, 750), (450 + s * 5, 795)]) | brush("#2f6e50", 9, start=1, end=0.5) | blur(5) for s in (-1, 1)] | opacity(0.7))
  | inside(both(curve([(376, 757), (410, 776), (444, 793)]) | brush("#efffd2", 6) | blur(5)) | opacity(0.6))
  | bind(["chest", "neck", "head"]) | draw("neck")

# ---- Cloak
fold = [([(300, 800), (258, 960), (222, 1200), (212, 1414)], 32), ([(390, 860), (366, 1020), (344, 1220), (350, 1414)], 25),
        ([(212, 870), (170, 1020), (138, 1210), (112, 1414)], 22)]
path("M392 744 C330 778 214 806 164 900 C108 1010 74 1210 58 1414 L842 1414 C826 1210 794 1010 738 900 C688 806 572 778 510 744 C500 800 470 836 450 850 C432 836 402 800 392 744 Z")
  | fill(linear((0, 740), (0, 1404), ["#2a6e4a", "#1a4e36", "#0c2a1d", "#071a11"]))
  | inside(both([curve(p) | brush("#03110b", w, start=0.6, end=0) | blur(14) for p, w in fold]) | opacity(0.75))
  | inside(both([curve([q + (-w * 0.8, 0) for q in p]) | brush("#7fd09a", w * 0.4, start=0.8, end=0.3) | blur(8) for p, w in fold]) | opacity(0.4))
  | shade(radial((450, 1030), 420, [fade(light, 0.75), "#5fd06a33", "#0000"]), "softlight")
  | grain(0.1, 1.5) | bind("chest") | draw("cloak")
def leaf(p, a, l, color) = {
  x = p[0]
  y = p[1]
  path("M0 0 C" + (l * 0.25) + " " + (-l * 0.34) + " " + (l * 0.75) + " " + (-l * 0.28) + " " + l + " 0 C" + (l * 0.75) + " " + (l * 0.28) + " " + (l * 0.25) + " " + (l * 0.34) + " 0 0 Z")
    | fill(linear(90, [mix(color, "#ffffff", 0.25), color, mix(color, ink, 0.4)]))
    | inside(curve([(0, 0), (l * 0.5, -1), (l, 0)]) | stroke("#e8ffc088", 1.4))
    | inside([curve([(l * i / 7, 0), (l * (i / 7 + 0.14), s * l * 0.2)]) | stroke("#e8ffc055", 1) for i in range(1, 6) for s in (-1, 1)])
    | rot(a, at=(0, 0)) | move(x, y)
}
both(group(
  path("M450 852 C410 830 372 790 366 704 C330 730 280 762 246 800 C290 850 380 880 450 896 Z")
    | fill(linear((260, 720), (440, 880), ["#3c8a5c", "#1d5a3d", "#103626"])) | grain(0.08, 1.5) | shadow(0, 8, 14, "#0009"),
  curve([(366, 704), (378, 775), (412, 826), (450, 852)]) | stroke(gold, 3.5),
  curve([(246, 800), (310, 856), (450, 896)]) | stroke(gold, 2.4),
  [leaf(along([(270, 805), (340, 838), (436, 868)], i / 8), -60 + (i % 2) * 110, 20, "#a9d06a") for i in range(9)]
)) | bind("chest") | draw("collar")
group(
  ellipse(450, 868, 25, 29) | fill(linear(60, ["#f4ffc4", gold, "#7c9a34"])) | shadow(0, 5, 8),
  ellipse(450, 868, 19, 23) | fill(radial((442, 858), 28, ["#eaffc4", "#4fd07a", "#0b6b3d", "#06331f"])),
  [curve([(450, 846), (436, 862), (450, 868), (464, 862), (450, 846)]) | stroke("#eaffc477", 1.2)],
  ellipse(442, 855, 5, 3) | fill("#fdfff4dd")
) | bind("chest") | draw("brooch")

# ---- Face
blink = keys([(0, 1), (2.1, 1), (2.2, 0.06), (2.32, 1), (5.9, 1), (5.98, 0.06), (6.08, 1), (6.2, 0.06), (6.32, 1), (8, 1)])
def eye(s) = {
  x = 450 + s * 49
  y = 536
  shape = path("M-28 6 C-14 -15 14 -20 30 -6 C18 11 -10 14 -28 6 Z") | scale(s, 1, at=(0, 0)) | move(x, y)
  iris = group(
    circle(x, y - 3, 14.5) | fill(radial((x, y), 14.5, ["#e6ff8a", "#7ddc4f", "#1f8a4a", "#0a3f28"])),
    [curve([polar((x, y - 3), 5.5, i * 9), polar((x, y - 3), rand(i + x, 8, 14), i * 9 + rand(i, -5, 5))])
      | stroke("#f1ffb066" if i % 2 == 0 else "#0a4a2c88", 0.8) for i in range(40)],
    circle(x, y - 3, 14) | stroke("#062a1acc", 2),
    ellipse(x, y - 3, 4.6, 7.4) | fill("#04140c"))
  open = group(
    shape | fill(linear((0, y - 16), (0, y + 12), ["#a9c4b0", "#f4fbe9"]))
      | inside(iris)
      | inside(ellipse(x, y - 20, 40, 12) | fill("#06231799") | blur(5))
      | inside([circle(x - 5, y - 8, 3.2) | fill("#fdfff4"), ellipse(x + 4, y + 4, 4, 2) | fill("#d9ffb0bb")]),
    curve([(x - s * 22, y + 9), (x, y + 13), (x + s * 29, y - 4)]) | brush("#1d543f", 2.4))
  lid = group(
    curve([(x - s * 30, y + 7), (x - s * 12, y - 11), (x + s * 12, y - 16), (x + s * 35, y - 10)]) | brush(ink, 8, start=0.8, end=0.7),
    [{ p = along([(x - s * 26, y + 3), (x - s * 12, y - 10), (x + s * 12, y - 15), (x + s * 34, y - 10)], t)
       l = 6 + 11 * t
       curve([p, p + (s * l * (0.1 + 0.35 * t), -l * 0.55), p + (s * l * (0.2 + 0.8 * t), -l * (1 - 0.3 * t))]) | brush(ink, 2.4, start=0, end=1) }
     for t in [i / 17 for i in range(18)]])
  group(open | scale(1, blink, at=(x, y + 8)), lid | scale(1, blink, at=(x, y + 8)),
    curve([(x - s * 26, y - 8), (x - s * 8, y - 25), (x + s * 16, y - 28), (x + s * 36, y - 17)]) | brush("#1d543f", 3))
}
def brow(s) = [{ t = i / 60
  p = along([(450 + s * 18, 512), (450 + s * 42, 496), (450 + s * 68, 492), (450 + s * 93, 507)], t) + (0, rand(i, -3, 3))
  curve([p, p + (s * 5, -4 + t * 4), p + (s * rand(i + 9, 8, 13), -4 + t * 8)]) | brush(mix("#8fae9c", "#f8fff4", rand(i + 4)), 2, start=0.3, end=1) } for i in range(61)]

face = path("M344 478 C338 548 356 602 398 645 C424 673 476 673 502 645 C544 602 562 548 556 478 C556 392 344 392 344 478 Z")
face | fill(radial((440, 580), 200, ["#dcf2bf", "#b4d79a", "#7db07e"]))
  | inside(soft(566, 590, 40, 120, "#1d543f", 32) | opacity(0.7))
  | inside(soft(340, 600, 22, 100, "#1d543f", 28) | opacity(0.5))
  | inside(both(soft(386, 596, 28, 16, "#4fae6a", 22) | opacity(0.4)))
  | inside(both(soft(402, 526, 36, 18, "#1f5a44", 16) | opacity(0.6)))
  | inside(both(soft(390, 566, 22, 8, "#f6ffdf", 14) | opacity(0.6)))
  | inside(soft(450, 655, 32, 10, "#f2ffd5", 14) | opacity(0.5))
  | inside([soft(462, 566, 8, 34, "#2f6e50", 10) | opacity(0.45), soft(450, 608, 19, 5, "#2f6e50", 7) | opacity(0.6),
            soft(448, 552, 4, 34, "#f8ffe5", 6) | opacity(0.7), ellipse(448, 590, 4.5, 3.4) | fill("#f8ffe5cc") | blur(2)])
  | inside([circle(450 + (1 if rand(i) < 0.5 else -1) * rand(i + 100, 6, 82), rand(i + 200, 556, 600), rand(i + 300, 0.7, 1.9))
            | fill(fade("#2e683c", rand(i + 400, 0.2, 0.5))) for i in range(46)])
  | inside(path("M330 380 L570 380 L570 492 C520 470 380 470 330 492 Z") | fill("#0c3324") | blur(24) | opacity(0.85))
  | shade(linear((0, 680), (0, 570), [fade(light, 0.4), "#0000"]), "screen")
  | grain(0.03) | bind("head") | draw("face", z=1)
group(
  both(curve([(434, 601), (439, 597), (444, 600)]) | brush("#1f4c37", 3)),
  path("M416 628 C430 621 442 617 450 621 C458 617 470 621 485 627 C468 632 432 633 416 628 Z") | fill(linear(90, ["#1d6b48", "#124a34"])),
  path("M416 628 C434 633 468 632 485 627 C474 645 428 647 416 628 Z") | fill(linear(90, ["#2f8f5e", "#1e6a47"]))
    | inside(soft(450, 638, 14, 2.5, "#d8ffd0", 3)),
  curve([(414, 627), (432, 631), (450, 630), (468, 631), (488, 625)]) | brush("#0c3022", 3),
  soft(450, 653, 16, 2.5, "#2f6e50", 6) | opacity(0.7),
  circle(489, 641, 2.4) | fill("#24543a"),
  eye(-1), eye(1), brow(-1), brow(1)
) | bind("head") | draw("features", z=1)

# ---- White hair
white = ["#3f6151", "#7f9f8e", "#c3d8c8", "#f4fbf0", "#ffffff"]
def orb_light(h) = h | shade(radial((450, 1030), 330, [fade(light, 0.9), fade(light, 0)]), "multiply")
strands([(449, 404), (398, 428), (354, 488), (339, 570), (346, 660), (372, 760), (356, 870), (322, 980), (330, 1120)],
        [(444, 398), (330, 408), (262, 474), (232, 580), (214, 700), (184, 820), (194, 940), (156, 1050), (160, 1190)],
        count=5600, width=1.5, colors=white, locks=13, root=0.8, seed=2, sway=46, variety=0.8)
  | bind(["head", "L1", "L2", "L3", "L4"], sharpness=3) | shadow(0, 8, 18, "#04150eaa") | orb_light() | draw("hair left", z=2)
strands([(451, 404), (503, 428), (547, 488), (561, 570), (556, 660), (528, 750), (546, 860), (580, 970), (566, 1110)],
        [(456, 398), (572, 408), (640, 474), (670, 580), (690, 700), (730, 810), (716, 930), (756, 1040), (744, 1180)],
        count=5600, width=1.5, colors=white, locks=14, root=0.8, seed=3, sway=58, variety=0.8)
  | bind(["head", "R1", "R2", "R3", "R4"], sharpness=3) | shadow(0, 8, 18, "#04150eaa") | orb_light() | draw("hair right", z=2)

# ---- Hat
cone = path("M306 420 C346 330 388 262 436 178 C470 116 546 74 648 128 C664 138 676 152 672 166 C640 146 590 152 572 206 C562 262 578 340 598 420 Z")
creases = [[(392, 262), (440, 278), (500, 268), (566, 236)], [(424, 206), (470, 226), (520, 214), (572, 190)],
           [(356, 330), (400, 319), (450, 322), (486, 338)], [(468, 150), (500, 172), (550, 166), (590, 150)]]
cone | fill(linear((330, 0), (610, 0), ["#0f3a28", "#2f7a50", "#1c5538", "#0a2a1c"]))
  | inside(poly([(520, 120), (520, 230), (540, 330), (540, 430), (620, 430), (590, 200), (690, 170), (640, 100)]) | fill("#05180f") | blur(30) | opacity(0.7))
  | inside([curve(c) | brush("#04140c", 12) | blur(5) for c in creases] | opacity(0.7))
  | inside([curve([p + (0, -8) for p in c]) | brush("#7fd49a", 4) | blur(2) for c in creases] | opacity(0.4))
  | inside(curve([(436, 178), (480, 116), (560, 98), (648, 128)]) | stroke("#d9ffb0", 7) | blur(8))
  | inside(curve([(290, 392), (450, 344), (616, 392)]) | stroke(linear(0, ["#4b6b1e", "#a9c94a", "#54741f"]), 40))
  | grain(0.16, 2) | bind(["hat", "tip"], sharpness=5) | draw("hat")
brim = ellipse(450, 424, 340, 60)
group(
  brim | fill(radial((450, 454), 340, ["#06150e", "#0b2519", "#143d29"]))
    | inside([curve([(450 + 90 * cos(rad(i * 3)), 424 + 16 * sin(rad(i * 3))), (450 + 340 * cos(rad(i * 3)), 424 + 60 * sin(rad(i * 3)))]) | stroke("#5fae7a22", 1.4) for i in range(120)]),
  brim | stroke(linear(0, ["#2c7048", "#5aa873", "#9ddc92"]), 7)
) | rot(-2, at=(450, 424)) | bind("head") | draw("brim")
[leaf((372, 366), a, l, c) for a, l, c in [(-143, 58, "#4c9a4a"), (-100, 64, "#6cbb52"), (-60, 56, "#3f8a4d"), (-178, 44, "#357a45")]]
  | shadow(2, 4, 6) | bind("hat") | draw("leaves", z=1)
[circle(x, y, 8) | fill(radial((x - 3, y - 3), 11, ["#f4ffd0", "#9ed65a", "#3f7a28"])) for x, y in [(366, 362), (380, 358), (373, 372)]]
  | bind("hat") | draw("berries", z=1)

# ---- Orb
pulse = sine(0.75, 1.25, cycles=2)
ball = circle(450, 1030, 60)
group(
  circle(450, 1030, 330) | fill(radial(["#b9ff7a88", "#5fd06a44", "#2a8a5011", "#0000"])) | opacity(sine(0.7, 1, cycles=2)) | blend("screen"),
  ball | fill(radial((440, 1018), 66, ["#fbffe6", "#d3ff8a", "#7ee05a", "#2f9a4e"]))
    | inside([curve([polar((450, 1030), 58, i * 41), (450 + rand(i, -34, 34), 1030 + rand(i + 9, -34, 34)), polar((450, 1030), rand(i + 5, 10, 50), i * 41 + 115)])
              | brush("#fdffe0" if i % 3 > 0 else "#1f9a4a", rand(i + 3, 3, 9)) for i in range(16)]
             | blur(2.5) | rot(sine(-40, 40), at=(450, 1030)) | opacity(0.7))
    | glow(26, light, pulse),
  [{ a = i * 20
     p = (450 + 104 * cos(rad(a)), 1030 + 36 * sin(rad(a)))
     group(curve([p + (0, 7), p + (0, -7)]), curve([p + (0, -7), p + (5, -3 + rand(i, 0, 5)), p + (0, rand(i + 4, 0, 4))]))
       | stroke("#f1ffc6", 1.5) | opacity(sine(0.2, 1, cycles=2, phase=i / 18)) } for i in range(18) if i < 11 or i > 16]
) | move(0, sine(-7, 7)) | draw("orb", z=6)

# ---- Fireflies
[{ x = rand(i, 20, 880)
   y = rand(i + 60, 430, 1380)
   r = rand(i + 30, 9, 17)
   circle(x, y, r) | fill(radial([(0, "#fbffe0"), (0.13, "#f0ffc0"), (0.2, fade(light, 0.55)), (1, fade(light, 0))]))
     | move(noise(-30, 30, seed=i), noise(-26, 26, seed=i + 40)) | opacity(sine(0.05, 1, cycles=2 + i % 2, phase=rand(i + 8))) }
 for i in range(44) if abs(rand(i, 20, 880) - 450) > 190 or rand(i + 60, 430, 1380) > 1120]
  | draw("fireflies", z=7)
rect(0, 0, 900, 1404) | fill(radial((450, 690), 960, [(0, "#0000"), (0.5, "#0000"), (1, "#020a06d9")])) | draw("vignette", z=8)

# ---- Movement
clip("idle", 8)
pose("chest", scale_x=sine(1, 1.012, cycles=2))
pose("head", rot=1.2 + noise(-2, 2, cycles=2, seed=5), y=sine(0, 2, cycles=2, phase=0.15))
pose("hat", rot=noise(-1, 1, cycles=2, seed=9))
chain(["tip"], wind=(5, 0), stiffness=60, gusts=3)
# The wind comes from the left: it presses one side against her and lifts the other.
chain(["L1", "L2", "L3", "L4"], wind=(1.8, 0), gust=1.4, gusts=2, stiffness=40, damping=5)
chain(["R1", "R2", "R3", "R4"], wind=(3, -0.3), gust=1.1, gusts=2, stiffness=36, damping=5)
