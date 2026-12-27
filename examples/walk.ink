# The walk from SPEC.md on a simple figure, transparent for use as a sprite.
canvas(400, 440)

bone("body", (200, 230), (200, 110))
bone("head", (200, 110), (204, 40), parent="body")
def leg(side, x) = [bone(n + side, a, b, parent=p) for n, a, b, p in [
  ("thigh_", (x, 230), (x + 8, 315), "body"),
  ("shin_", (x + 8, 315), (x, 400), "thigh_" + side),
  ("foot_", (x, 400), (x + 34, 408), "shin_" + side)]]
leg("near", 200)
leg("far", 208)
def arm(side) = [bone("upper_" + side, (200, 130), (196, 185), parent="body"),
                 bone("fore_" + side, (196, 185), (206, 236), parent="upper_" + side)]
arm("near")
arm("far")

def limb(points, color, w, bones) = curve(points) | stroke(color, w) | bind(bones)
def draw_leg(side, x, color, shoe) = group(
  limb([(x, 230), (x + 8, 315), (x, 392)], color, 30, ["thigh_" + side, "shin_" + side]),
  path("M" + (x - 17) + " 418 V395 Q" + x + " 378 " + (x + 16) + " 394 L" + (x + 40) + " 404 Q" + (x + 48) + " 412 " + (x + 44) + " 418 Z")
    | fill(shoe) | bind("foot_" + side))
def draw_arm(side, color, hand) = group(
  limb([(200, 130), (196, 185), (206, 228)], color, 24, ["upper_" + side, "fore_" + side]),
  circle(207, 238, 14) | fill(hand) | bind("fore_" + side))

draw_arm("far", "#22526b", "#c98f69") | draw("far arm")
draw_leg("far", 208, "#1f2b45", "#3a231c") | draw("far leg")
draw_leg("near", 200, "#2f4066", "#5c382b") | draw("near leg")
path("M170 118 Q200 96 232 118 Q240 180 230 246 H172 Q162 180 170 118 Z")
  | fill(linear(0, ["#1f5a76", "#3f93ad"])) | shade(linear(90, ["#0000", "#0005"])) | bind("body") | draw("shirt")
group(
  circle(206, 62, 44) | fill(radial((222, 46), 62, ["#ffdcb8", "#e3a47c"])),
  path("M163 66 Q158 12 210 14 Q250 16 250 48 Q226 34 200 42 Q196 60 184 64 Q182 84 176 90 Z") | fill("#6b2f1d"),
  ellipse(232, 62, 4.5, 8) | fill("#26201d"),
  curve([(222, 86), (232, 88), (240, 84)]) | brush("#8a3c2c", 4)
) | bind("head") | draw("head")
draw_arm("near", "#2c6f8c", "#edb48c") | draw("near arm")

def foot(home, start) = home + keys([(i / 12, { p = (i / 12 + start) % 1
    (lerp(34, -34, p / 0.6), 0) if p < 0.6 else (lerp(-34, 34, (p - 0.6) / 0.4), -20 * sin(pi * (p - 0.6) / 0.4)) })
    for i in range(13)], ease="linear")
clip("walk", 1)
ik(["thigh_near", "shin_near"], foot((200, 400), 0))
ik(["thigh_far", "shin_far"], foot((208, 398), 0.5))
aim(["foot_near", "foot_far"])
pose("body", y=sine(8, 2, cycles=2), rot=3)
aim("head", sine(-1, 2, cycles=2))
pose("upper_near", rot=sine(34, -34))
pose("upper_far", rot=sine(-34, 34))
pose(["fore_near", "fore_far"], rot=-22)
