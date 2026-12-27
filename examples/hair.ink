# One lock of white hair in the wind.
canvas(500, 700, linear(90, ["#0b2219", "#1d4a36"]))

bone("head", (250, 60), (250, 110))
bone("h1", (250, 110), (245, 260), parent="head")
bone("h2", (245, 260), (255, 410), parent="h1")
bone("h3", (255, 410), (240, 600), parent="h2")

strands([(200, 70), (190, 230), (205, 400), (190, 640)],
        [(310, 70), (320, 230), (300, 400), (310, 640)],
        count=1800, colors=["#3d5a4c", "#a9c4b4", "#fafff6"], locks=6)
  | bind(["head", "h1", "h2", "h3"])
  | draw("hair")

clip("wind", 3)
chain(["h1", "h2", "h3"], wind=(5, 0))
