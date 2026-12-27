# inkbone

Draw, rig and animate 2D figures from one text file. Built for AI agents, usable by anyone with a terminal.

<img src="docs/witch-wind.webp" width="480" alt="A green witch with long white hair that moves in the wind, holding a glowing orb">

The witch above is one text file: [examples/witch.ink](examples/witch.ink), 13 bones, no picture used.

<img src="docs/ranger-walk.webp" width="300" alt="A small forest ranger with a hooded cape, walking">

This [ranger](examples/ranger.ink) was made by an AI agent that knew nothing but the output of `inkbone spec`.

Any script can become pixel art, with one line in it or with `--pixel 6`:

<img src="docs/witch-pixel.webp" width="450" alt="The same witch as animated pixel art"> <img src="docs/ranger-pixel.webp" width="300" alt="The ranger as a pixel art sprite">

inkbone is a single program without a window. You describe shapes, bones and movement in a script, it writes a
picture, a sprite sheet for your game, or an animation. An agent can look at the result and improve the script.

```
bone("h1", (250, 110), (245, 260), parent="head")

strands([(200, 70), (190, 230), (190, 640)], [(310, 70), (320, 230), (310, 640)],
        count=1800, colors=["#3d5a4c", "#a9c4b4", "#fafff6"])
  | bind(["head", "h1", "h2", "h3"])
  | draw("hair")

clip("wind", 3)
chain(["h1", "h2", "h3"], wind=(5, 0))
```

Outlines are bent first and painted afterwards. Gradients, light and every single hair stay sharp while they move,
instead of a finished picture being stretched.

## What it does

- **Drawing:** shapes, SVG paths, smooth curves, tapered brush lines, gradients, blur, glow, shadows, blend modes,
  shading inside a shape, grain, and hair made of thousands of strands.
- **Rigging:** bones, stiff and bending parts, IK for arms and planted feet.
- **Movement:** keys, sine and noise, and chains that swing in the wind by themselves. Loops close without a jump.
- **Output:** PNG, sprite sheet with JSON, GIF, APNG, single frames, and a contact sheet to judge a movement.
- **Checks:** invisible parts, loops that jump, targets out of reach and sudden jumps are reported in plain words.
- **Two ways in:** command line and MCP server. No GPU, no network, no other programs needed.

## Install

You need [Rust](https://rustup.rs) 1.88 or newer.

```
cargo install --git https://github.com/Sunnyflames/inkbone
```

## Use

```
inkbone eval examples/hair.ink --out hair.png --out hair.gif
inkbone eval examples/hair.ink --out hair.sheet.png --bones
inkbone check examples/hair.ink
inkbone spec
```

`inkbone --help` lists all options. The language is described in [SPEC.md](SPEC.md), which is also what `inkbone spec`
prints. More scripts are in [examples](examples).

### With an AI agent

For Claude Code:

```
claude mcp add inkbone -- inkbone mcp --root path/to/your/project
```

Other MCP clients start the same command, `inkbone mcp --root FOLDER`. There are two tools: `inkbone_spec` explains
the language, `inkbone_eval` runs a script and returns a report with a preview picture. The server reads and writes
only below the root folder.

Agents without MCP can use the command line, `--json` gives a report they can parse.

### In a game

`hero.spritesheet.png` comes with `hero.spritesheet.json`: cell size, columns, and for every clip its first frame,
number of frames and speed. `origin` tells where the top left corner of the canvas lies in a cell. Leave out the
background in `canvas(width, height)` to get transparent sprites.

## State

Version 0.1, young. The language may still change. Not included yet: text, importing pictures, vector output and video
(turn single frames into a video with ffmpeg).

## Licence

[MIT](LICENSE)
