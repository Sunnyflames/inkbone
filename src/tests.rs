use crate::job::{Job, Options};
use crate::{eval, rig};
use kurbo::Point;
use tiny_skia::Pixmap;

fn still(src: &str) -> Pixmap {
    Job::new(src, Options::default()).unwrap_or_else(|e| panic!("{e}")).still(1.0)
}

fn rgba(p: &Pixmap, x: u32, y: u32) -> [u8; 4] {
    let c = p.pixel(x, y).unwrap().demultiply();
    [c.red(), c.green(), c.blue(), c.alpha()]
}

fn fails(src: &str) -> String {
    match Job::new(src, Options::default()) {
        Ok(_) => panic!("should not run: {src}"),
        Err(e) => e,
    }
}

fn warnings(src: &str) -> String {
    Job::new(src, Options::default()).unwrap().report()["warnings"].to_string()
}

#[test]
fn language() {
    // The size of the square is the result of each expression.
    for (e, want) in [
        ("1 + 2 * 3", 7),
        ("2 ** 3 ** 1 - 1", 7),
        ("-2 ** 2 + 11", 7),
        ("7 if 1 < 2 and not false else 3", 7),
        ("len([i for i in range(20) if i % 3 == 0])", 7),
        ("[1, 2, 7][-1]", 7),
        ("((1, 2) + (6, 1))[0]", 7),
        ("f(2)", 7),
        ("f(b=1, a=3)", 7),
        ("{ a = 3; b = a + 1; a + b }", 7),
        ("[x * y for x, y in [(1, 7)]][0]", 7),
        ("rec(6)", 7),
        ("clamp(99, 1, 7)", 7),
        ("20 | min(7)", 7),
    ] {
        let src = format!(
            "def f(a, b=3) = a * 2 + b\ndef rec(n) = 1 if n == 0 else rec(n - 1) + 1\ncanvas(20, 20)\nv = {e}\nrect(0, 0, v, v)\n  # note\n  | fill(\"#f00\")\n  | draw()"
        );
        let p = still(&src);
        assert_eq!((rgba(&p, want - 1, 0)[3], rgba(&p, want, 0)[3]), (255, 0), "{e}");
    }
}

#[test]
fn mistakes_say_where_and_what() {
    for (src, part) in [
        ("canvas(10, 10)\ncircl(1, 2, 3)", "line 2: unknown function `circl`, did you mean `circle`?"),
        ("circle(1, 2)", "circle: `r` is missing. Usage: circle(x, y, r)"),
        ("circle(1, 2, 3, q=4)", "circle has no `q`"),
        ("circle(1, 2, \"a\")", "`r` must be a finite number, found the text"),
        ("x = [1, 2", "line 1: `[` is never closed"),
        ("x = 1 +", "expected a value, found the end of the line"),
        ("y = nope", "`nope` is not defined"),
        ("circle(1, 2, 3) | fill(\"red\")", "must be a colour"),
        ("circle(1, 2, 3) | bind(\"arm\")", "there is no bone \"arm\""),
        ("def f(x) = f(x)\nf(1)", "calls itself too often"),
        ("x = 1 / 0", "division by zero"),
        ("circle(1, 2, 3)", "draws nothing"),
        ("circle(1, 2, 3) | blur(3) | fill(\"#f00\")", "must come before blur"),
        ("circle(1, 2, 3) | blend(\"add\") | opacity(1)", "put blend(...) after"),
        ("circle(1, 2, 3e9)", "far too large"),
        ("def f(x) = nofn(x)", "unknown function `nofn`"),
        ("x = 1 if true else crcle(1, 2, 3)", "did you mean `circle`?"),
        ("canvas(99999, 1)", "between 1 and 8192"),
        ("def f(x) = circle(x, 1)\nf(1)", "in f(), called on line 2"),
        ("a = [0]\nb = [[[1 for i in range(9999)] for j in range(9999)]]", "too long"),
        ("keys([(1, 0), (0, 1)])", "the times must rise"),
    ] {
        let e = fails(src);
        assert!(e.contains(part), "{src}\n  gave: {e}\n  want: {part}");
    }
    let deep = format!("x = {}1{}", "(".repeat(5000), ")".repeat(5000));
    assert!(fails(&deep).contains("nested too deeply"));
    let minus = format!("x = {}1", "-".repeat(5000));
    assert!(fails(&minus).contains("nested too deeply"));
}

#[test]
fn paint_and_looks() {
    let p = still("canvas(100, 100, \"#fff\")\nrect(0, 0, 100, 50) | fill(linear(0, [\"#000\", \"#fff\"])) | draw()");
    assert!(rgba(&p, 5, 10)[0] < 20 && rgba(&p, 95, 10)[0] > 235 && rgba(&p, 50, 80) == [255; 4]);
    // `inside` and `shade` keep the outline.
    let p = still(
        "canvas(100, 100)\ncircle(50, 50, 20) | fill(\"#f00\") | inside(rect(0, 0, 50, 100) | fill(\"#00f\")) | shade(\"#000\", \"screen\") | draw()",
    );
    assert_eq!((rgba(&p, 40, 50), rgba(&p, 60, 50), rgba(&p, 10, 50)[3]), ([0, 0, 255, 255], [255, 0, 0, 255], 0));
    // A blur keeps the amount of paint and spreads evenly.
    let p = still("canvas(200, 200)\nrect(80, 80, 40, 40) | fill(\"#fff\") | blur(24) | draw()");
    let sum: u64 = p.pixels().iter().map(|c| c.alpha() as u64).sum();
    assert!((sum as f64 / (1600.0 * 255.0) - 1.0).abs() < 0.03, "{sum}");
    assert!(rgba(&p, 76, 100)[3].abs_diff(rgba(&p, 123, 100)[3]) < 4);
}

#[test]
fn bones_carry_and_bend() {
    let base =
        "canvas(200, 200)\nbone(\"a\", (100, 100), (150, 100))\nbone(\"b\", (150, 100), (190, 100), parent=\"a\")\n";
    // A quarter turn clockwise: right becomes down.
    let p = still(&format!(
        "{base}rect(140, 95, 10, 10) | fill(\"#f00\") | bind(\"a\") | draw()\nclip(\"c\", 1)\npose(\"a\", rot=90)"
    ));
    assert!(rgba(&p, 100, 145)[3] == 255 && rgba(&p, 145, 100)[3] == 0);
    // A bent line keeps its width.
    let bent = still(&format!(
        "{base}path(\"M100 100 H190\") | stroke(\"#f00\", 20) | bind([\"a\", \"b\"]) | draw()\nclip(\"c\", 1)\npose(\"b\", rot=90)"
    ));
    let across = (0..200).filter(|x| rgba(&bent, *x, 130)[3] > 128).count();
    assert!((17..=23).contains(&across), "{across}");
}

#[test]
fn ik_meets_its_target() {
    let s = eval::run(
        "bone(\"a\", (0, 0), (50, 0))\nbone(\"b\", (50, 0), (90, 0), parent=\"a\")\nbone(\"c\", (90, 0), (120, 0), parent=\"b\")\n\
         circle(1, 1, 1) | fill(\"#fff\") | draw()\n\
         clip(\"two\", 1)\nik([\"a\", \"b\"], keys([(0, (60, 30)), (1, (10, 70))]), bend=-1)\n\
         clip(\"three\", 1)\nik([\"a\", \"b\", \"c\"], (40, 80))\n\
         clip(\"far\", 1)\nik([\"a\", \"b\"], (500, 0))",
    )
    .unwrap();
    assert!(rig::solve(&s, &s.clips[0]).ik_miss < 0.01);
    assert!(rig::solve(&s, &s.clips[1]).ik_miss < 0.5);
    assert!((rig::solve(&s, &s.clips[2]).ik_miss - 410.0).abs() < 0.1);
}

#[test]
fn swing_is_a_loop_at_any_frame_rate() {
    for fps in [6, 12, 24, 60, 120] {
        let s = eval::run(&format!(
            "bone(\"r\", (0, 0), (0, 10))\nbone(\"a\", (0, 10), (0, 60), parent=\"r\")\nbone(\"b\", (0, 60), (0, 110), parent=\"a\")\n\
             circle(1, 1, 1) | fill(\"#fff\") | draw()\nclip(\"c\", 2, fps={fps})\npose(\"r\", x=sine(0, 60))\nchain([\"a\", \"b\"], wind=(6, 0))"
        ))
        .unwrap();
        let m = rig::solve(&s, &s.clips[0]);
        let tip = |i: usize| m.frames[i][2] * Point::new(0.0, 110.0);
        assert_eq!(m.frames.len(), fps * 2 + 1);
        assert!(tip(0).distance(tip(fps * 2)) < 0.1, "{fps} fps");
        // The movement itself must not depend on the frame rate.
        let half = tip(fps);
        assert!(half.distance(Point::new(60.0, 110.0)) < 60.0 && half.is_finite());
        let far = (0..fps * 2).map(|i| tip(i).distance(tip(0))).fold(0.0, f64::max);
        assert!((40.0..160.0).contains(&far), "{fps} fps: {far}");
    }
}

#[test]
fn report_finds_problems() {
    let head = "canvas(100, 100)\nbone(\"a\", (50, 90), (50, 10))\n";
    let part = "rect(40, 10, 20, 80) | fill(\"#f00\") | bind(\"a\") | draw(\"stick\")\n";
    assert_eq!(warnings(&format!("{head}{part}clip(\"c\", 1)\npose(\"a\", rot=sine(-20, 20))")), "[]");
    assert!(
        warnings(&format!("{head}{part}clip(\"c\", 1)\npose(\"a\", rot=keys([(0, 0), (1, 80)]))"))
            .contains("the loop jumps")
    );
    assert!(warnings(&format!("{head}{part}clip(\"c\", 1)")).contains("nothing visible moves"));
    assert!(warnings(&format!("{head}{part}circle(500, 5, 9) | fill(\"#fff\") | draw(\"lost\")")).contains("lost"));
    assert!(warnings(&format!("{head}{part}circle(50, 5, 9) | draw(\"bare\")")).contains("bare"));
}

#[test]
fn examples_run_without_warnings() {
    for f in std::fs::read_dir("examples").unwrap() {
        let p = f.unwrap().path();
        if p.extension().is_some_and(|e| e == "ink") {
            // Small checks are enough here, `check` renders everything.
            let src = std::fs::read_to_string(&p).unwrap();
            let j = Job::new(&src, Options::default()).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            assert_eq!(j.report()["warnings"].to_string(), "[]", "{}", p.display());
        }
    }
}

#[test]
fn spec_lists_every_function() {
    for n in crate::builtins::names() {
        let word = |c: char| !(c.is_ascii_alphanumeric() || c == '_');
        assert!(crate::SPEC.split(word).any(|w| w == n), "SPEC.md does not mention `{n}`");
    }
}

#[test]
fn animated_values_can_be_calculated_with() {
    let s = eval::run(
        "bone(\"a\", (0, 0), (10, 0))\nbone(\"b\", (10, 0), (20, 0), parent=\"a\")\ncircle(1, 1, 1) | fill(\"#fff\") | draw()\nclip(\"c\", 1)\n\
         pose(\"a\", x=-sine(0, 10) * 2 + 5, rot=sine(0, 90))\npose(\"b\", y=((1, 2) + (3, 4))[1])\naim(\"b\", 30)",
    )
    .unwrap();
    let m = rig::solve(&s, &s.clips[0]);
    assert!((m.frames[12][0] * Point::ZERO).distance(Point::new(-15.0, 0.0)) < 1e-6);
    let b = |i: usize| (m.frames[i][1] * Point::new(20.0, 0.0) - m.frames[i][1] * Point::new(10.0, 0.0)).atan2();
    assert!((0..24).all(|i| (b(i).to_degrees() - 30.0).abs() < 1e-6));
}

#[test]
fn ik_bends_as_drawn_and_feet_do_not_slide() {
    let src = std::fs::read_to_string("examples/walk.ink").unwrap();
    let j = Job::new(&src, Options { trace: vec!["shin_near".into()], quick: true, ..Default::default() }).unwrap();
    let r = j.report();
    let tips = r["tips"]["shin_near"].as_array().unwrap();
    let x = |i: usize| tips[i][0].as_f64().unwrap();
    for (i, tip) in tips.iter().enumerate().take(14).skip(1) {
        assert!((x(i - 1) - x(i) - 68.0 / 14.4).abs() < 0.3, "frame {i}: {} to {}", x(i - 1), x(i));
        assert_eq!(tip[1], 400.0);
    }
    // The knee stays in front of the line from hip to ankle.
    let m = rig::solve(&j.scene, &j.scene.clips[0]);
    let bone = |n: &str| j.scene.bones.iter().position(|b| b.name == n).unwrap();
    let (thigh, shin) = (bone("thigh_near"), bone("shin_near"));
    for f in &m.frames {
        let (hip, knee, foot) = (
            f[thigh] * j.scene.bones[thigh].head,
            f[thigh] * j.scene.bones[thigh].tail,
            f[shin] * j.scene.bones[shin].tail,
        );
        assert!((knee - hip).cross(foot - hip) > 0.0);
    }
}

#[test]
fn a_stencil_needs_no_paint_but_forgotten_paint_is_reported() {
    let p = still("canvas(40, 40)\nrect(0, 0, 40, 40) | fill(\"#f00\") | clip_to(rect(0, 0, 20, 40)) | draw()");
    assert!(rgba(&p, 5, 5)[3] == 255 && rgba(&p, 30, 5)[3] == 0);
    let w = warnings("canvas(40, 40)\ngroup(rect(0, 0, 40, 40) | fill(\"#f00\"), circle(9, 9, 5)) | draw(\"g\")");
    assert!(w.contains("contains 1 shape without fill"), "{w}");
}

#[test]
fn a_shrinking_or_mirrored_limb_still_reaches() {
    let part = "circle(1, 1, 1) | fill(\"#fff\") | draw()\n";
    let s = eval::run(&format!(
        "bone(\"a\", (50, 90), (50, 50))\nbone(\"b\", (50, 50), (50, 10), parent=\"a\")\n{part}clip(\"c\", 1)\n\
         pose(\"b\", scale_x=keys([(0, 1), (0.5, 0), (1, 1)]))\nik([\"a\", \"b\"], (60, 20))"
    ))
    .unwrap();
    assert!(rig::solve(&s, &s.clips[0]).frames.iter().flatten().all(|m| m.is_finite()));
    let s = eval::run(&format!(
        "bone(\"r\", (100, 180), (100, 100))\nbone(\"u\", (120, 60), (150, 80), parent=\"r\")\n\
         bone(\"f\", (150, 80), (170, 50), parent=\"u\")\n{part}clip(\"c\", 1)\npose(\"r\", scale_y=-1)\nik([\"u\", \"f\"], (50, 40))"
    ))
    .unwrap();
    assert!(rig::solve(&s, &s.clips[0]).ik_miss < 0.01);
}

#[test]
fn clips_fill_their_time_exactly() {
    for (seconds, fps) in [(0.5, 3), (1.0, 24), (1.3, 7), (2.0, 60), (0.7, 120)] {
        let s = eval::run(&format!("circle(1, 1, 1) | fill(\"#fff\") | draw()\nclip(\"c\", {seconds}, fps={fps})"))
            .unwrap();
        let c = &s.clips[0];
        assert!((c.time(c.frames()) - seconds).abs() < 1e-9);
    }
}

#[test]
fn motion_does_not_depend_on_the_length() {
    let motion = |s: f64| {
        let src = format!(
            "canvas(100, 100)\ncircle(50, 50, 20) | fill(\"#f00\") | move(sine(-20, 20, cycles={s}), 0) | draw()\nclip(\"c\", {s})"
        );
        Job::new(&src, Options::default()).unwrap().report()["clips"][0]["motion"].as_f64().unwrap()
    };
    let (short, long) = (motion(2.0), motion(20.0));
    assert!((short / long - 1.0).abs() < 0.15, "{short} {long}");
}

#[test]
fn names_from_the_spec_work() {
    still(
        "canvas(20, 20)\nx = range(n=3)\nrect(0, 0, 9, 9) | fill(linear(angle=90, colors=[\"#000\", fade(\"#fff\", alpha=0.5)]))\n\
         | inside(other=circle(3, 3, 3) | fill(radial(colors=[\"#000\", \"#fff\"]))) | clip_to(other=circle(5, 5, 5)) | opacity(v=0.5) | draw()",
    );
}

#[test]
fn pixel_art_has_a_clean_grid_and_one_palette() {
    let src = "canvas(120, 90)\npixel(size=6, colors=5, outline=\"#010203\")\n\
               circle(60, 45, 30) | fill(radial([\"#ffe0a0\", \"#a03020\", \"#201040\"])) | move(sine(-12, 12), 0) | draw()\nclip(\"c\", 1, fps=8)";
    let mut colors = std::collections::BTreeSet::new();
    for time in [0.0, 0.25, 0.5, 0.75] {
        let p = Job::new(src, Options { time, ..Default::default() }).unwrap().still(1.0);
        assert_eq!((p.width(), p.height()), (120, 90));
        for y in 0..90 {
            for x in 0..120 {
                let c = rgba(&p, x, y);
                assert_eq!(c, rgba(&p, x / 6 * 6, y / 6 * 6));
                assert!(c[3] == 0 || c[3] == 255);
                if c[3] == 255 {
                    colors.insert(c);
                }
            }
        }
    }
    assert!((4..=6).contains(&colors.len()), "{colors:?}");
    assert!(colors.contains(&[1, 2, 3, 255]));
    // One pixel per grid cell.
    let small = Job::new(src, Options::default()).unwrap().still(1.0 / 6.0);
    assert_eq!((small.width(), small.height()), (20, 15));
    let red = "canvas(16, 16)\npixel(4, [\"#ff0000\", \"#0000ff\"])\nrect(0, 0, 16, 16) | fill(\"#c02020\") | draw()";
    assert_eq!(rgba(&still(red), 8, 8), [255, 0, 0, 255]);
}

#[test]
fn hair_moves_unevenly_and_in_a_loop() {
    let src = "canvas(300, 300)\nstrands([(60, 20), (60, 280)], [(240, 20), (240, 280)], count=900, sway=30, colors=[\"#000\", \"#fff\"]) | draw()\nclip(\"c\", 4)";
    let j = Job::new(src, Options::default()).unwrap();
    let r = j.report();
    assert!(r["warnings"].as_array().unwrap().is_empty(), "{r}");
    assert!(r["clips"][0]["loop_seam"].as_f64().unwrap() < 0.01);
    let at = |time: f64| Job::new(src, Options { time, ..Default::default() }).unwrap().still(1.0);
    let (a, b) = (at(0.0), at(1.0));
    let change = |y0: u32, y1: u32| -> u64 {
        (y0..y1)
            .flat_map(|y| (0..300).map(move |x| (x, y)))
            .map(|(x, y)| rgba(&a, x, y)[3].abs_diff(rgba(&b, x, y)[3]) as u64)
            .sum()
    };
    assert!(change(240, 280) > change(20, 60) * 10, "roots stay, tips move");
}
