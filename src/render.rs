//! Turns a scene at one moment into pixels. Outlines are bent first and painted afterwards,
//! so edges, gradients and light stay sharp while the drawing moves.

use crate::rig;
use crate::scene::*;
use kurbo::{Affine, BezPath, ParamCurve, ParamCurveArclen, PathSeg, Point, Rect, Shape as _, Vec2};
use tiny_skia::{
    BlendMode, FillRule, GradientStop, IntRect, LineCap, LineJoin, LinearGradient, PathBuilder, Pixmap, PixmapPaint,
    PremultipliedColorU8, RadialGradient, Shader, SpreadMode, Stroke, Transform,
};

pub struct Frame<'a> {
    pub scene: &'a Scene,
    pub pose: &'a rig::Pose,
    pub t: f64,
    pub dur: f64,
    pub scale: f64,
}

#[derive(Clone)]
enum Map<'a> {
    Fixed(Affine),
    Skin(&'a Bind),
}

type Maps<'a> = Vec<Map<'a>>;

impl Blend {
    fn skia(self) -> BlendMode {
        match self {
            Blend::Normal => BlendMode::SourceOver,
            Blend::Multiply => BlendMode::Multiply,
            Blend::Screen => BlendMode::Screen,
            Blend::Overlay => BlendMode::Overlay,
            Blend::Add => BlendMode::Plus,
            Blend::SoftLight => BlendMode::SoftLight,
        }
    }
}

pub fn pixel_size(scene: &Scene, scale: f64) -> (u32, u32) {
    let s = |v: f64| ((v * scale).round() as u32).max(1);
    (s(scene.width), s(scene.height))
}

impl<'a> Frame<'a> {
    pub fn render(&self) -> Pixmap {
        let mut out = self.blank();
        if let Some(p) = &self.scene.background {
            let page = Rect::new(0.0, 0.0, self.scene.width, self.scene.height);
            let maps = vec![Map::Fixed(Affine::scale(self.scale))];
            self.fill(&mut out, &page.to_path(0.1), page, p, &maps);
        }
        for d in &self.scene.draws {
            self.draw(&d.shape, &vec![Map::Fixed(Affine::scale(self.scale))], &mut out);
        }
        out
    }

    /// One drawn part alone on a transparent page.
    pub fn render_part(&self, part: &'a Draw) -> Pixmap {
        let mut out = self.blank();
        self.draw(&part.shape, &vec![Map::Fixed(Affine::scale(self.scale))], &mut out);
        out
    }

    fn blank(&self) -> Pixmap {
        let (w, h) = pixel_size(self.scene, self.scale);
        Pixmap::new(w, h).expect("canvas size is checked by the script")
    }

    fn val(&self, v: &Val) -> f64 {
        v.at(self.t, self.dur)
    }

    fn map(&self, maps: &Maps, mut p: Point) -> Point {
        for m in maps.iter().rev() {
            p = match m {
                Map::Fixed(a) => *a * p,
                Map::Skin(b) => self.skin(b, p),
            };
        }
        p
    }

    fn skin(&self, b: &Bind, p: Point) -> Point {
        let dist: Vec<f64> = b
            .bones
            .iter()
            .map(|&i| {
                let bone = &self.scene.bones[i];
                let d = bone.tail - bone.head;
                let u = ((p - bone.head).dot(d) / d.hypot2().max(1e-9)).clamp(0.0, 1.0);
                p.distance(bone.head + d * u) + 1e-3
            })
            .collect();
        let near = dist.iter().copied().fold(f64::MAX, f64::min);
        let (mut sum, mut total) = (Vec2::ZERO, 0.0);
        for (&i, d) in b.bones.iter().zip(&dist) {
            let w = (near / d).powf(b.sharpness);
            sum += (self.pose[i] * p).to_vec2() * w;
            total += w;
        }
        (sum / total).to_point()
    }

    /// A single transform, when nothing in the stack bends.
    fn rigid(&self, maps: &Maps) -> Option<Affine> {
        let mut m = Affine::IDENTITY;
        for x in maps {
            m *= match x {
                Map::Fixed(a) => *a,
                Map::Skin(b) if b.bones.len() == 1 => self.pose[b.bones[0]],
                Map::Skin(_) => return None,
            };
        }
        Some(m)
    }

    fn bend(&self, path: &BezPath, maps: &Maps) -> BezPath {
        if let Some(m) = self.rigid(maps) {
            return m * path.clone();
        }
        // Cut long pieces first, so that straight lines can bend as well.
        let mut out = BezPath::new();
        let f = |p: Point| self.map(maps, p);
        for sub in subpaths(path) {
            let closed = matches!(sub.elements().last(), Some(kurbo::PathEl::ClosePath));
            let mut first = true;
            for seg in sub.segments() {
                if first {
                    out.move_to(f(seg.start()));
                    first = false;
                }
                let n = (seg.arclen(1.0) / 14.0).ceil().clamp(1.0, 400.0) as usize;
                for i in 0..n {
                    let c = match seg.subsegment(i as f64 / n as f64..(i + 1) as f64 / n as f64) {
                        PathSeg::Line(l) => {
                            out.line_to(f(l.p1));
                            continue;
                        }
                        s => s.to_cubic(),
                    };
                    out.curve_to(f(c.p1), f(c.p2), f(c.p3));
                }
            }
            if closed && !first {
                out.close_path();
            }
        }
        out
    }

    fn shader(&self, paint: &Paint, bounds: Rect, maps: &Maps, alpha: f64) -> Option<Shader<'static>> {
        let stops = |s: &Stops| s.iter().map(|(t, c)| GradientStop::new(*t as f32, c.skia(alpha))).collect::<Vec<_>>();
        let radial = |c: Point, r: f64, s: &Stops| {
            let m = self.map(maps, c);
            let r = r * self.local_scale(maps);
            RadialGradient::new(pt(m), 0.0, pt(m), r.max(1e-3) as f32, stops(s), SpreadMode::Pad, Transform::identity())
        };
        let linear = |a: Point, b: Point, s: &Stops| {
            let (a, b) = (self.map(maps, a), self.map(maps, b));
            LinearGradient::new(pt(a), pt(b), stops(s), SpreadMode::Pad, Transform::identity())
        };
        match paint {
            Paint::Solid(c) => Some(Shader::SolidColor(c.skia(alpha))),
            Paint::Linear(a, b, s) => linear(*a, *b, s),
            Paint::Radial(c, r, s) => radial(*c, *r, s),
            Paint::LinearBox(angle, s) => {
                let d = Vec2::from_angle(angle.to_radians());
                let half = (d.x.abs() * bounds.width() + d.y.abs() * bounds.height()) / 2.0;
                linear(bounds.center() - d * half, bounds.center() + d * half, s)
            }
            Paint::RadialBox(c, r, s) => radial(
                Point::new(bounds.x0 + c.x * bounds.width(), bounds.y0 + c.y * bounds.height()),
                r * bounds.width().max(bounds.height()),
                s,
            ),
        }
    }

    fn paint(&self, p: &Paint, bounds: Rect, maps: &Maps, alpha: f64) -> Option<tiny_skia::Paint<'static>> {
        Some(tiny_skia::Paint { shader: self.shader(p, bounds, maps, alpha)?, anti_alias: true, ..Default::default() })
    }

    /// Fills a path that is already in its final place.
    fn fill(&self, out: &mut Pixmap, rest: &BezPath, bounds: Rect, p: &Paint, maps: &Maps) {
        if let (Some(path), Some(paint)) = (skia_path(&self.bend(rest, maps)), self.paint(p, bounds, maps, 1.0)) {
            out.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }

    fn geo(&self, g: &Geo, maps: &Maps, alpha: f64, out: &mut Pixmap) {
        let bent = self.bend(&g.path, maps);
        let bounds = g.path.bounding_box();
        let size = self.local_scale(maps);
        let Some(path) = skia_path(&bent) else { return };
        if let Some(p) = g.fill.as_ref().and_then(|p| self.paint(p, bounds, maps, alpha)) {
            out.fill_path(&path, &p, FillRule::Winding, Transform::identity(), None);
        }
        if let Some((p, w)) = &g.stroke
            && let Some(p) = self.paint(p, bounds, maps, alpha)
        {
            let s = Stroke {
                width: (w * size) as f32,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Default::default()
            };
            out.stroke_path(&path, &p, &s, Transform::identity(), None);
        }
        if let Some((p, w, start, end)) = &g.brush
            && let Some(p) = self.paint(p, bounds, maps, alpha)
        {
            for sub in subpaths(&bent) {
                let line = sample(&sub, 3.0);
                let n = line.len().max(2) - 1;
                let width = |i: usize| {
                    let s = i as f64 / n as f64;
                    let a = if *start > 0.0 { (s / (start * 0.5)).min(1.0).sqrt() } else { 1.0 };
                    let b = if *end > 0.0 { ((1.0 - s) / (end * 0.5)).min(1.0).sqrt() } else { 1.0 };
                    w * size * a.min(b)
                };
                if let Some(r) = ribbon(&line, width) {
                    out.fill_path(&r, &p, FillRule::Winding, Transform::identity(), None);
                }
            }
        }
    }

    /// How much a line or a radius grows. Bending alone never changes a width.
    fn local_scale(&self, maps: &Maps) -> f64 {
        let size = |a: &Affine| a.determinant().abs().sqrt();
        maps.iter()
            .map(|m| match m {
                Map::Fixed(a) => size(a),
                Map::Skin(b) => b.bones.iter().map(|i| size(&self.pose[*i])).sum::<f64>() / b.bones.len() as f64,
            })
            .product()
    }

    fn draw(&self, shape: &'a Shape, maps: &Maps<'a>, out: &mut Pixmap) {
        match shape {
            Shape::Geo(g) => self.geo(g, maps, 1.0, out),
            Shape::Strands(s) => self.strands(s, maps, out),
            Shape::Group(items) => items.iter().for_each(|s| self.draw(s, maps, out)),
            Shape::Fx(child, fx) => self.effect(child, fx, maps, out),
        }
    }

    fn layer(&self, shape: &'a Shape, maps: &Maps<'a>) -> Pixmap {
        let mut l = self.blank();
        self.draw(shape, maps, &mut l);
        l
    }

    fn effect(&self, child: &'a Shape, fx: &'a Fx, maps: &Maps<'a>, out: &mut Pixmap) {
        let with = |m: Map<'a>| {
            let mut v = maps.clone();
            v.push(m);
            v
        };
        let around =
            |c: Point, m: Affine| Map::Fixed(Affine::translate(c.to_vec2()) * m * Affine::translate(-c.to_vec2()));
        let px = |v: f64| v * self.scale;
        match fx {
            Fx::Move(x, y) => self.draw(child, &with(Map::Fixed(Affine::translate((self.val(x), self.val(y))))), out),
            Fx::Rotate(a, c) => self.draw(child, &with(around(*c, Affine::rotate(self.val(a).to_radians()))), out),
            Fx::Scale(x, y, c) => {
                self.draw(child, &with(around(*c, Affine::scale_non_uniform(self.val(x), self.val(y)))), out)
            }
            Fx::Bind(b) => {
                // The binding closest to the shape wins.
                let mut v: Maps = maps.iter().filter(|m| matches!(m, Map::Fixed(_))).cloned().collect();
                v.push(Map::Skin(b));
                self.draw(child, &v, out)
            }
            Fx::Opacity(v) => {
                let a = self.val(v).clamp(0.0, 1.0);
                match child {
                    _ if a <= 0.0 => {}
                    // A single painted outline needs no layer of its own.
                    Shape::Geo(g)
                        if g.fill.is_some() as u8 + g.stroke.is_some() as u8 + g.brush.is_some() as u8 == 1 =>
                    {
                        self.geo(g, maps, a, out)
                    }
                    _ => put(out, &self.layer(child, maps), a, Blend::Normal),
                }
            }
            Fx::Blend(b) => put(out, &self.layer(child, maps), 1.0, *b),
            Fx::Blur(r) => {
                let mut l = self.layer(child, maps);
                blur(&mut l, px(self.val(r)));
                put(out, &l, 1.0, Blend::Normal);
            }
            Fx::Glow(r, color, strength) => {
                let l = self.layer(child, maps);
                let mut g = tinted(&l, *color);
                blur(&mut g, px(self.val(r)));
                let mut s = self.val(strength).max(0.0);
                while s > 0.0 {
                    put(out, &g, s.min(1.0), Blend::Screen);
                    s -= 1.0;
                }
                put(out, &l, 1.0, Blend::Normal);
            }
            Fx::Shadow(x, y, r, color) => {
                let l = self.layer(child, maps);
                let mut s = tinted(&l, *color);
                blur(&mut s, px(*r));
                let p = PixmapPaint::default();
                out.draw_pixmap(
                    px(*x).round() as i32,
                    px(*y).round() as i32,
                    s.as_ref(),
                    &p,
                    Transform::identity(),
                    None,
                );
                put(out, &l, 1.0, Blend::Normal);
            }
            Fx::Clip(by) => {
                let mut l = self.layer(child, maps);
                keep_inside(&mut l, &self.layer(by, maps));
                put(out, &l, 1.0, Blend::Normal);
            }
            Fx::Inside(over, blend) => {
                let mut base = self.layer(child, maps);
                let top = self.layer(over, maps);
                cover(&mut base, top, *blend);
                put(out, &base, 1.0, Blend::Normal);
            }
            Fx::Shade(p, blend) => {
                let mut base = self.layer(child, maps);
                let mut top = self.blank();
                let box_ = rest_bounds(child).unwrap_or(Rect::ZERO);
                if let Some(paint) = self.paint(p, box_, maps, 1.0) {
                    let (w, h) = (top.width() as f32, top.height() as f32);
                    let all = tiny_skia::Rect::from_xywh(0.0, 0.0, w, h).unwrap();
                    top.fill_rect(all, &paint, Transform::identity(), None);
                }
                cover(&mut base, top, *blend);
                put(out, &base, 1.0, Blend::Normal);
            }
            Fx::Grain(amount, size, seed) => {
                let mut l = self.layer(child, maps);
                grain(&mut l, *amount, (size * self.scale).max(1.0), *seed);
                put(out, &l, 1.0, Blend::Normal);
            }
        }
    }

    fn strands(&self, h: &Strands, maps: &Maps, out: &mut Pixmap) {
        const STEPS: usize = 18;
        // Locks: uneven in width and length, each one gathers into a tip.
        let mut edges = vec![0.0];
        for i in 0..h.locks {
            edges.push(edges[i] + 0.5 + hash(h.seed + i as f64 * 1.7) * 1.3);
        }
        let total = edges[h.locks];
        let lock = |i: usize| {
            let r = |k: f64| hash(h.seed * 3.1 + i as f64 * 5.3 + k);
            (edges[i] / total, edges[i + 1] / total, 0.8 + r(0.1) * 0.2, r(0.2) * 0.3 - 0.15)
        };
        let gather = |s: f64| {
            let x = ((s - 0.4) / 0.6).clamp(0.0, 1.0);
            1.0 - x * x * (3.0 - 2.0 * x) * h.gather
        };
        let place = |u: f64, s: f64| spline(&h.inner, s).lerp(spline(&h.outer, s), u);
        let dark = h.colors[0];

        // A dark bed below, so that no gaps show between the strands.
        for i in 0..h.locks {
            let (a, b, len, _) = lock(i);
            let mid = (a + b) / 2.0;
            let half = (b - a) / 2.0 + 0.012;
            let side = |sign: f64| {
                (0..=30).map(move |k| k as f64 / 30.0).map(move |s| {
                    let u = (mid + sign * half * gather(s)).clamp(0.0, 1.0);
                    place(u, s * len)
                })
            };
            let mut p = BezPath::new();
            for (k, q) in side(-1.0).chain(side(1.0).collect::<Vec<_>>().into_iter().rev()).enumerate() {
                let q = self.map(maps, q);
                if k == 0 { p.move_to(q) } else { p.line_to(q) }
            }
            p.close_path();
            if let Some(p) = skia_path(&p) {
                let paint = tiny_skia::Paint {
                    shader: Shader::SolidColor(dark.skia(1.0)),
                    anti_alias: true,
                    ..Default::default()
                };
                out.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
            }
        }

        let size = self.local_scale(maps);
        for n in 0..h.count {
            let r = |k: f64| hash(h.seed * 17.0 + n as f64 * 13.37 + k * 0.618);
            let pick = r(1.0);
            let i = (0..h.locks).find(|i| pick <= edges[i + 1] / total).unwrap_or(h.locks - 1);
            let (a, b, len, light) = lock(i);
            let u = r(2.0);
            let stray = r(3.0) < h.stray;
            let end = len * (0.82 + 0.2 * r(4.0));
            let from = if r(5.0) < 0.3 { 0.5 * r(6.0) * end } else { 0.0 };
            let amp = if stray { h.wave * (2.0 + 4.0 * r(7.0)) + 6.0 } else { h.wave * r(7.0) };
            let phase = r(8.0) * std::f64::consts::TAU;
            let mut line = [Point::ZERO; STEPS + 1];
            let mut ats = [0.0; STEPS + 1];
            for (k, (p, at)) in line.iter_mut().zip(&mut ats).enumerate() {
                let s = from + (end - from) * k as f64 / STEPS as f64;
                let g = if stray { 1.0 } else { gather(s / len) };
                let x = (a + b) / 2.0 + (u - 0.5) * (b - a) * g * 1.12;
                let w = amp * s * (s * 9.0 + phase).sin();
                *p = self.map(maps, place(x, s) + Vec2::new(w, w * 0.25));
                *at = s;
            }
            // Light: bright on the bulge of each lock, dark between locks, with bands along the fall.
            let tone = |s: f64| {
                let bulge = (u * std::f64::consts::PI).sin();
                let band = (s * 13.0 + a * 19.0 + h.seed).sin();
                let root = h.root * (1.0 - s / 0.14).clamp(0.0, 1.0);
                0.32 + light + 0.42 * bulge + 0.22 * h.shine * band + 0.09 * (u * 17.0 + a * 40.0).sin() - root
                    + (r(9.0) - 0.5) * 0.18
            };
            let alpha = if stray { 0.55 } else { 0.85 };
            let w = h.width * (0.5 + r(10.0)) * size;
            hair(out, &line, |k| {
                let c = ramp(&h.colors, tone(ats[k]));
                (w * (1.0 - 0.75 * (k as f64 / STEPS as f64).powi(3)), c.0.map(|v| v * 255.0), alpha)
            });
        }
    }

    /// Bones on top of a finished picture.
    pub fn draw_bones(&self, out: &mut Pixmap) {
        for (b, m) in self.scene.bones.iter().zip(self.pose) {
            let s = Affine::scale(self.scale) * *m;
            let (h, t) = (s * b.head, s * b.tail);
            let d = t - h;
            let side = Vec2::new(-d.y, d.x) * 0.09;
            let mut p = BezPath::new();
            p.move_to(h);
            p.line_to(h + d * 0.18 + side);
            p.line_to(t);
            p.line_to(h + d * 0.18 - side);
            p.close_path();
            let Some(p) = skia_path(&p) else { continue };
            let mut paint = tiny_skia::Paint { anti_alias: true, ..Default::default() };
            paint.set_color_rgba8(255, 200, 40, 170);
            out.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
            paint.set_color_rgba8(20, 20, 20, 255);
            out.stroke_path(&p, &paint, &Stroke { width: 1.2, ..Default::default() }, Transform::identity(), None);
        }
    }
}

fn pt(p: Point) -> tiny_skia::Point {
    tiny_skia::Point::from_xy(p.x as f32, p.y as f32)
}

fn subpaths(p: &BezPath) -> Vec<BezPath> {
    let mut out: Vec<BezPath> = vec![];
    for e in p.elements() {
        if matches!(e, kurbo::PathEl::MoveTo(_)) || out.is_empty() {
            out.push(BezPath::new());
        }
        out.last_mut().unwrap().push(*e);
    }
    out
}

fn skia_path(p: &BezPath) -> Option<tiny_skia::Path> {
    let mut b = PathBuilder::new();
    for e in p.elements() {
        use kurbo::PathEl::*;
        let f = |p: &Point| (p.x as f32, p.y as f32);
        match e {
            MoveTo(a) => b.move_to(f(a).0, f(a).1),
            LineTo(a) => b.line_to(f(a).0, f(a).1),
            QuadTo(a, c) => b.quad_to(f(a).0, f(a).1, f(c).0, f(c).1),
            CurveTo(a, c, d) => b.cubic_to(f(a).0, f(a).1, f(c).0, f(c).1, f(d).0, f(d).1),
            ClosePath => b.close(),
        }
    }
    b.finish()
}

fn sample(p: &BezPath, step: f64) -> Vec<Point> {
    let mut out = vec![];
    for seg in p.segments() {
        let n = (seg.arclen(0.5) / step).ceil().clamp(1.0, 400.0) as usize;
        if out.is_empty() {
            out.push(seg.start());
        }
        out.extend((1..=n).map(|i| seg.eval(i as f64 / n as f64)));
    }
    out
}

/// Draws one thin strand straight into the picture. Thousands of these are far quicker than filled outlines.
/// `at` gives width, colour (0 to 255) and opacity for every point of the line.
fn hair(out: &mut Pixmap, line: &[Point], at: impl Fn(usize) -> (f64, [f32; 4], f32)) {
    let (w, h) = (out.width() as i32, out.height() as i32);
    let data = out.data_mut();
    let mut from = at(0);
    for i in 1..line.len() {
        let to = at(i);
        let (p, q) = (line[i - 1], line[i]);
        let d = q - p;
        let len2 = d.hypot2();
        if len2 < 1e-9 {
            continue;
        }
        let n = Vec2::new(-d.y, d.x) / len2.sqrt();
        let reach = from.0.max(to.0) * 0.5 + 0.5;
        let y0 = ((p.y.min(q.y) - reach).floor() as i32).max(0);
        let y1 = ((p.y.max(q.y) + reach).ceil() as i32).min(h);
        let (bx0, bx1) = (p.x.min(q.x) - reach, p.x.max(q.x) + reach);
        for y in y0..y1 {
            let fy = y as f64 + 0.5 - p.y;
            let (mut x0, mut x1) = (bx0, bx1);
            if n.x.abs() > 1e-6 {
                let mid = p.x - fy * n.y / n.x;
                let half = reach / n.x.abs();
                x0 = x0.max(mid - half);
                x1 = x1.min(mid + half);
            }
            for x in (x0.floor() as i32).max(0)..(x1.ceil() as i32).min(w) {
                let v = Vec2::new(x as f64 + 0.5 - p.x, fy);
                // Every pixel belongs to exactly one piece of the line.
                let u = v.dot(d) / len2;
                if !(0.0..1.0).contains(&u) {
                    continue;
                }
                let width = from.0 + (to.0 - from.0) * u;
                let mut cover = (width * 0.5 + 0.5 - v.dot(n).abs()).clamp(0.0, 1.0);
                if width < 1.0 {
                    cover *= width / (width * 0.5 + 0.5);
                }
                let u = u as f32;
                let a = cover as f32 * (from.2 + (to.2 - from.2) * u) * (from.1[3] + (to.1[3] - from.1[3]) * u) / 255.0;
                if a < 0.002 {
                    continue;
                }
                let o = (y * w + x) as usize * 4;
                let alpha = (255.0 * a + data[o + 3] as f32 * (1.0 - a) + 0.5) as u8;
                for k in 0..3 {
                    let c = from.1[k] + (to.1[k] - from.1[k]) * u;
                    data[o + k] = ((c * a + data[o + k] as f32 * (1.0 - a) + 0.5) as u8).min(alpha);
                }
                data[o + 3] = alpha;
            }
        }
        from = to;
    }
}

/// A closed outline around a line whose width changes along the way.
fn ribbon(line: &[Point], width: impl Fn(usize) -> f64) -> Option<tiny_skia::Path> {
    let n = line.len();
    if n < 2 {
        return None;
    }
    let edge = |i: usize, sign: f64| {
        let d = line[(i + 1).min(n - 1)] - line[i.saturating_sub(1)];
        let l = d.hypot();
        let nrm = if l > 1e-9 { Vec2::new(-d.y, d.x) / l } else { Vec2::ZERO };
        pt(line[i] + nrm * (sign * width(i) * 0.5))
    };
    let mut b = PathBuilder::new();
    let s = edge(0, 1.0);
    b.move_to(s.x, s.y);
    for i in 1..n {
        let p = edge(i, 1.0);
        b.line_to(p.x, p.y);
    }
    for i in (0..n).rev() {
        let p = edge(i, -1.0);
        b.line_to(p.x, p.y);
    }
    b.close();
    b.finish()
}

pub fn rest_bounds(s: &Shape) -> Option<Rect> {
    match s {
        Shape::Geo(g) => (!g.path.elements().is_empty()).then(|| g.path.bounding_box()),
        Shape::Strands(h) => {
            let mut it = h.inner.iter().chain(&h.outer);
            let f = *it.next()?;
            Some(it.fold(Rect::from_points(f, f), |r, p| r.union_pt(*p)))
        }
        Shape::Group(v) => v.iter().filter_map(|s| rest_bounds(s)).reduce(|a, b| a.union(b)),
        Shape::Fx(c, fx) => {
            let b = rest_bounds(c)?;
            let at = |c: &Point, m: Affine| {
                (Affine::translate(c.to_vec2()) * m * Affine::translate(-c.to_vec2())).transform_rect_bbox(b)
            };
            Some(match fx {
                Fx::Move(x, y) => b + Vec2::new(x.at(0.0, 0.0), y.at(0.0, 0.0)),
                Fx::Rotate(a, c) => at(c, Affine::rotate(a.at(0.0, 0.0).to_radians())),
                Fx::Scale(x, y, c) => at(c, Affine::scale_non_uniform(x.at(0.0, 0.0), y.at(0.0, 0.0))),
                _ => b,
            })
        }
    }
}

/// Smallest box around everything that is not fully transparent.
pub fn painted(p: &Pixmap) -> Option<IntRect> {
    let w = p.width() as usize;
    let (mut x0, mut x1, mut y0, mut y1) = (usize::MAX, 0, usize::MAX, 0);
    for (y, row) in p.pixels().chunks_exact(w).enumerate() {
        if let Some(a) = row.iter().position(|c| c.alpha() > 0) {
            let b = row.iter().rposition(|c| c.alpha() > 0).unwrap();
            x0 = x0.min(a);
            x1 = x1.max(b);
            y0 = y0.min(y);
            y1 = y;
        }
    }
    (x0 != usize::MAX)
        .then(|| IntRect::from_xywh(x0 as i32, y0 as i32, (x1 - x0 + 1) as u32, (y1 - y0 + 1) as u32))
        .flatten()
}

fn put(out: &mut Pixmap, layer: &Pixmap, opacity: f64, blend: Blend) {
    let Some(r) = painted(layer) else { return };
    let Some(cut) = layer.clone_rect(r) else {
        return;
    };
    let p = PixmapPaint { opacity: opacity as f32, blend_mode: blend.skia(), ..Default::default() };
    out.draw_pixmap(r.x(), r.y(), cut.as_ref(), &p, Transform::identity(), None);
}

fn mul(a: u8, b: u8) -> u8 {
    ((a as u32 * b as u32 + 127) / 255) as u8
}

fn keep_inside(l: &mut Pixmap, mask: &Pixmap) {
    for (p, m) in l.data_mut().as_chunks_mut::<4>().0.iter_mut().zip(mask.pixels()) {
        for v in p {
            *v = mul(*v, m.alpha());
        }
    }
}

/// Lays `top` over `base` without changing the outline of `base`.
fn cover(base: &mut Pixmap, mut top: Pixmap, blend: Blend) {
    let alpha: Vec<u8> = base.pixels().iter().map(|p| p.alpha()).collect();
    keep_inside(&mut top, base);
    put(base, &top, 1.0, blend);
    for (p, a) in base.data_mut().as_chunks_mut::<4>().0.iter_mut().zip(alpha) {
        p[3] = a;
        for v in &mut p[..3] {
            *v = (*v).min(a);
        }
    }
}

fn tinted(l: &Pixmap, c: Rgba) -> Pixmap {
    let mut out = l.clone();
    for p in out.pixels_mut() {
        let a = p.alpha() as f32 / 255.0 * c.0[3];
        let f = |i: usize| (c.0[i] * a * 255.0 + 0.5) as u8;
        let alpha = (a * 255.0 + 0.5) as u8;
        *p = PremultipliedColorU8::from_rgba(f(0).min(alpha), f(1).min(alpha), f(2).min(alpha), alpha).unwrap();
    }
    out
}

fn noise(x: u32, y: u32, seed: u32) -> f32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) & 0xffff) as f32 / 65535.0
}

fn grain(l: &mut Pixmap, amount: f64, size: f64, seed: f64) {
    let w = l.width();
    for (i, p) in l.data_mut().as_chunks_mut::<4>().0.iter_mut().enumerate() {
        if p[3] == 0 {
            continue;
        }
        let (x, y) = (i as u32 % w, i as u32 / w);
        let n = noise((x as f64 / size) as u32, (y as f64 / size) as u32, seed as u32);
        let k = 1.0 + (n - 0.5) * 2.0 * amount as f32;
        let a = p[3] as f32;
        for v in &mut p[..3] {
            *v = (*v as f32 * k + 0.5).clamp(0.0, a) as u8;
        }
    }
}

/// Soft blur. Large radii work on a smaller copy, and a little noise hides colour steps.
fn blur(l: &mut Pixmap, radius: f64) {
    if radius < 0.3 {
        return;
    }
    let Some(r) = painted(l) else { return };
    let (w, h) = (l.width() as i32, l.height() as i32);
    let pad = (radius * 2.6).ceil() as i32 + 2;
    let (x0, y0) = ((r.x() - pad).max(0), (r.y() - pad).max(0));
    let (x1, y1) = ((r.right() + pad).min(w), (r.bottom() + pad).min(h));
    let f = ((radius / 5.0).floor() as i32).max(1);
    let (cw, ch) = (((x1 - x0 + f - 1) / f) as usize, ((y1 - y0 + f - 1) / f) as usize);
    let mut a = vec![[0f32; 4]; cw * ch];
    let src = l.data();
    for cy in 0..ch {
        for cx in 0..cw {
            let (mut s, mut n) = ([0f32; 4], 0f32);
            for y in (y0 + cy as i32 * f)..(y0 + (cy as i32 + 1) * f).min(y1) {
                for x in (x0 + cx as i32 * f)..(x0 + (cx as i32 + 1) * f).min(x1) {
                    let o = (y * w + x) as usize * 4;
                    for k in 0..4 {
                        s[k] += src[o + k] as f32;
                    }
                    n += 1.0;
                }
            }
            a[cy * cw + cx] = s.map(|v| v / n);
        }
    }
    // Three box passes come close to a Gaussian with sigma = radius / 2.
    let half = ((radius / f as f64 / 2.0).powi(2) + 1.0 / 12.0).sqrt() - 1.0 / 12f64.sqrt();
    let mut b = vec![[0f32; 4]; a.len()];
    for _ in 0..3 {
        box_pass(&a, &mut b, cw, ch, half as f32);
        box_pass(&b, &mut a, ch, cw, half as f32);
    }
    let data = l.data_mut();
    for y in y0..y1 {
        for x in x0..x1 {
            let g = |v: i32, o: i32, n: usize| {
                let c = ((v - o) as f32 + 0.5) / f as f32 - 0.5;
                let c = c.clamp(0.0, (n - 1) as f32);
                let i = (c as usize).min(n.saturating_sub(2));
                (i, (i + 1).min(n - 1), c - i as f32)
            };
            let (ax, bx, tx) = g(x, x0, cw);
            let (ay, by, ty) = g(y, y0, ch);
            let d = noise(x as u32, y as u32, 7);
            let mut v = [0f32; 4];
            for (k, v) in v.iter_mut().enumerate() {
                let top = a[ay * cw + ax][k] * (1.0 - tx) + a[ay * cw + bx][k] * tx;
                let low = a[by * cw + ax][k] * (1.0 - tx) + a[by * cw + bx][k] * tx;
                *v = top * (1.0 - ty) + low * ty;
            }
            let o = (y * w + x) as usize * 4;
            let alpha = (v[3] + d).floor().min(255.0);
            for k in 0..3 {
                data[o + k] = (v[k] + d).floor().min(alpha) as u8;
            }
            data[o + 3] = alpha as u8;
        }
    }
}

/// Averages along rows and writes the result turned by 90 degrees.
fn box_pass(src: &[[f32; 4]], dst: &mut [[f32; 4]], w: usize, h: usize, half: f32) {
    let whole = half.floor() as i32;
    let part = half - whole as f32;
    let size = 2.0 * half + 1.0;
    for y in 0..h {
        let row = &src[y * w..(y + 1) * w];
        let at = |i: i32| row[i.clamp(0, w as i32 - 1) as usize];
        let mut sum = [0f32; 4];
        for i in -whole..=whole {
            let p = at(i);
            for k in 0..4 {
                sum[k] += p[k];
            }
        }
        for x in 0..w as i32 {
            let (l, r) = (at(x - whole - 1), at(x + whole + 1));
            dst[x as usize * h + y] = std::array::from_fn(|k| (sum[k] + part * (l[k] + r[k])) / size);
            let out = at(x - whole);
            for k in 0..4 {
                sum[k] += r[k] - out[k];
            }
        }
    }
}
