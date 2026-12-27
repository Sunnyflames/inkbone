# The example from SPEC.md
canvas(400, 500, linear(90, ["#0c1a2b", "#24405c"]))

skin = "#e8b48c"
blink = keys([(0, 1), (1, 1), (1.08, 0.1), (1.16, 1)])

bone("body", (200, 420), (200, 220))
bone("upper", (240, 240), (310, 280), parent="body")
bone("fore", (310, 280), (350, 200), parent="upper")

curve([(240, 240), (310, 280), (350, 200)])
  | stroke(skin, 26) | bind(["upper", "fore"]) | draw("arm")
rect(150, 200, 100, 240, round=30)
  | fill(linear(0, ["#7a2f3c", "#c4545f"]))
  | shade(linear(90, ["#0000", "#0006"]))
  | bind("body") | draw("coat")
group(
  circle(200, 160, 60) | fill(radial((180, 140), 90, ["#ffd9b8", skin])),
  [ellipse(200 + s * 24, 160, 6, 9) | fill("#222") | scale(1, blink) for s in (-1, 1)]
) | bind("body") | draw("head")

clip("wave", 2)
pose("body", rot=sine(-2, 2))
pose("fore", rot=sine(-25, 25, cycles=2))
