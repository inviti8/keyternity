//! Motion paths (docs/MOTION_PATH.md): a bone travels a drawn curve.
//!
//! A path belongs to one bone on one animation layer, beside the layer's generators.
//! Its nodes carry the timing (seconds to travel here, seconds to stay) and what the
//! bone does on the way (scale, turning to follow the curve, easing, draw order).
//! `sample` is the whole of playback: a pure function of the path and the layer's time,
//! which `layers::evaluate_in` turns into channel values. Everything else (exports,
//! flattening, Bake to Keys) samples the same function frame by frame.

use crate::shared::*;
use std::f32::consts::{PI, TAU};

/// What a path does at its end.
#[derive(PartialEq, serde::Serialize, serde::Deserialize, Clone, Copy, Debug, Default)]
pub enum PathRepeat {
    /// travel once, and stay at the end
    #[default]
    Once,
    /// start again from the first node
    Loop,
    /// there, then back the same way
    PingPong,
}

/// How a node's two handles relate.
#[derive(PartialEq, serde::Serialize, serde::Deserialize, Clone, Copy, Debug, Default)]
pub enum NodeKind {
    /// no handles: straight lines meet here
    #[default]
    Corner,
    /// the handles mirror each other
    Smooth,
    /// two independent handles
    Cusp,
}

/// How speed changes over a segment.
#[derive(PartialEq, serde::Serialize, serde::Deserialize, Clone, Copy, Debug, Default)]
pub enum Ease {
    #[default]
    Linear,
    /// starts slowly
    In,
    /// arrives slowly
    Out,
    InOut,
}

impl Ease {
    /// The fraction of the distance covered after fraction `x` of the time.
    pub fn apply(&self, x: f32) -> f32 {
        let x = x.clamp(0., 1.);
        match self {
            Ease::Linear => x,
            Ease::In => x * x,
            Ease::Out => 1. - (1. - x) * (1. - x),
            Ease::InOut => x * x * (3. - 2. * x),
        }
    }
}

#[derive(PartialEq, serde::Serialize, serde::Deserialize, Clone, Debug)]
#[serde(default)]
pub struct PathNode {
    /// in the bone's parent space, like its position
    pub pos: Vec2,
    /// tangent offsets from `pos`
    pub handle_in: Vec2,
    pub handle_out: Vec2,
    pub kind: NodeKind,
    /// seconds to travel here from the previous node (the first node: from the last,
    /// when the path is closed)
    pub travel: f32,
    /// seconds to stay here before leaving
    pub hold: f32,
    /// multiplies the bone's scale
    pub scale: f32,
    /// how much the bone turns to follow the curve: 0 none, 1 fully, -1 reversed
    pub follow: f32,
    /// how speed changes on the way to the next node
    pub ease: Ease,
    /// draw order from this node on
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zindex: Option<i32>,
}

impl Default for PathNode {
    fn default() -> Self {
        PathNode {
            pos: Vec2::default(),
            handle_in: Vec2::default(),
            handle_out: Vec2::default(),
            kind: NodeKind::Corner,
            travel: 1.,
            hold: 0.,
            scale: 1.,
            follow: 0.,
            ease: Ease::Linear,
            zindex: None,
        }
    }
}

#[derive(PartialEq, serde::Serialize, serde::Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct MotionPath {
    pub bone_id: i32,
    pub nodes: Vec<PathNode>,
    /// the last node joins the first, so the bone comes back another way
    pub closed: bool,
    pub repeat: PathRepeat,
    /// seconds into the layer's time when travel starts
    pub start: f32,
    /// the direction the art faces (radians; 0 = right), for following and flipping
    pub facing: f32,
    /// mirror the bone while it travels away from `facing`
    pub flip: bool,
}

/// Where a path puts its bone at one moment.
#[derive(PartialEq, Clone, Copy, Debug)]
pub struct PathSample {
    pub pos: Vec2,
    /// multiplies the bone's scale
    pub scale: f32,
    /// added to the bone's rotation (radians)
    pub rot: f32,
    pub zindex: Option<i32>,
    /// mirrored, for travelling the other way
    pub flipped: bool,
}

/// How finely a segment's length is measured.
const STEPS: usize = 48;

fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

fn lerp(a: Vec2, b: Vec2, t: f32) -> Vec2 {
    a + (b - a) * t
}

fn dist(a: Vec2, b: Vec2) -> f32 {
    let d = b - a;
    (d.x * d.x + d.y * d.y).sqrt()
}

/// One stretch of curve between two nodes, measured.
struct Segment {
    p: [Vec2; 4],
    /// no handles: a line, which is measured exactly
    straight: bool,
    /// distance along the curve at each of `STEPS + 1` even parameters
    lengths: [f32; STEPS + 1],
}

impl Segment {
    fn new(a: &PathNode, b: &PathNode) -> Segment {
        let p = [a.pos, a.pos + a.handle_out, b.pos + b.handle_in, b.pos];
        let straight = dist(p[0], p[1]) + dist(p[2], p[3]) < 1e-6;
        let mut seg = Segment { p, straight, lengths: [0.; STEPS + 1] };
        let mut prev = p[0];
        for i in 1..=STEPS {
            let at = seg.point(i as f32 / STEPS as f32);
            seg.lengths[i] = seg.lengths[i - 1] + dist(prev, at);
            prev = at;
        }
        seg
    }

    fn point(&self, t: f32) -> Vec2 {
        let [a, b, c, d] = self.p;
        if self.straight {
            return lerp(a, d, t);
        }
        let (ab, bc, cd) = (lerp(a, b, t), lerp(b, c, t), lerp(c, d, t));
        lerp(lerp(ab, bc, t), lerp(bc, cd, t), t)
    }

    fn length(&self) -> f32 {
        self.lengths[STEPS]
    }

    /// The curve parameter at fraction `s` of the segment's length: travel is by
    /// distance, so the handles shape the route and never the speed.
    fn param(&self, s: f32) -> f32 {
        let want = s.clamp(0., 1.) * self.length();
        if self.length() <= 1e-6 {
            return s.clamp(0., 1.);
        }
        let i = self.lengths.partition_point(|l| *l < want).clamp(1, STEPS);
        let (a, b) = (self.lengths[i - 1], self.lengths[i]);
        let f = if b > a { (want - a) / (b - a) } else { 0. };
        (i as f32 - 1. + f) / STEPS as f32
    }

    /// The direction of travel at parameter `t` (radians), or `None` on a segment that
    /// goes nowhere. Measured across a short chord, which also holds at the ends of a
    /// straight segment (where the curve's own derivative is zero).
    fn angle(&self, t: f32) -> Option<f32> {
        let e = 0.5 / STEPS as f32;
        let d = self.point((t + e).min(1.)) - self.point((t - e).max(0.));
        (d.x.abs() + d.y.abs() > 1e-6).then(|| d.y.atan2(d.x))
    }

    /// How far the direction turns from parameter 0 to `t`, counting whole turns.
    fn turning(&self, t: f32) -> f32 {
        let Some(mut prev) = self.angle(0.) else { return 0. };
        let mut sum = 0.;
        let n = (t.clamp(0., 1.) * STEPS as f32).ceil() as usize;
        for i in 1..=n {
            let at = (i as f32 / STEPS as f32).min(t);
            if let Some(a) = self.angle(at) {
                sum += wrap(a - prev);
                prev = a;
            }
        }
        sum
    }
}

impl MotionPath {
    /// How many stretches of curve the path has.
    pub fn segments(&self) -> usize {
        match self.nodes.len() {
            0 | 1 => 0,
            n if self.closed => n,
            n => n - 1,
        }
    }

    /// The nodes a segment runs between.
    pub fn ends(&self, seg: usize) -> (usize, usize) {
        (seg, (seg + 1) % self.nodes.len().max(1))
    }

    /// Seconds for one lap: every hold and every stretch travelled.
    pub fn lap(&self) -> f32 {
        let holds: f32 = self.nodes.iter().map(|n| n.hold.max(0.)).sum();
        let travel: f32 = (0..self.segments()).map(|s| self.nodes[self.ends(s).1].travel.max(0.)).sum();
        holds + travel
    }

    /// Seconds for the whole pattern before it repeats (a ping-pong is two laps), or
    /// `None` for a path that plays once.
    pub fn cycle(&self) -> Option<f32> {
        match self.repeat {
            PathRepeat::Once => None,
            PathRepeat::Loop => Some(self.lap()),
            PathRepeat::PingPong => Some(self.lap() * 2.),
        }
    }

    /// When the bone arrives at each node on its first lap (seconds from the path's
    /// start; node 0 is 0), then when a closed path gets back to node 0.
    pub fn arrivals(&self) -> Vec<f32> {
        let mut out = vec![];
        let mut t = 0.;
        for (i, n) in self.nodes.iter().enumerate() {
            if i > 0 {
                t += n.travel.max(0.);
            }
            out.push(t);
            t += n.hold.max(0.);
        }
        if self.closed && self.nodes.len() > 1 {
            out.push(t + self.nodes[0].travel.max(0.));
        }
        out
    }

    /// Whether any node scales the bone, turns it, or sets its draw order: only then
    /// does the path drive those channels.
    pub fn drives_scale(&self) -> bool {
        self.flip || self.nodes.iter().any(|n| (n.scale - 1.).abs() > 1e-6)
    }
    pub fn drives_rot(&self) -> bool {
        self.nodes.iter().any(|n| n.follow.abs() > 1e-6)
    }
    pub fn drives_zindex(&self) -> bool {
        self.nodes.iter().any(|n| n.zindex.is_some())
    }

    /// The time within a lap (and whether travelling backward) at layer time `t`.
    fn lap_time(&self, t: f32) -> (f32, bool) {
        let lap = self.lap();
        let u = (t - self.start).max(0.);
        if lap <= 1e-6 {
            return (0., false);
        }
        match self.repeat {
            PathRepeat::Once => (u.min(lap), false),
            PathRepeat::Loop => (u.rem_euclid(lap), false),
            PathRepeat::PingPong => {
                let u = u.rem_euclid(lap * 2.);
                if u > lap { (lap * 2. - u, true) } else { (u, false) }
            }
        }
    }

    /// Whether the bone is mirrored on a segment: its chord heads away from `facing`.
    fn flips(&self, seg: usize, backward: bool) -> bool {
        if !self.flip {
            return false;
        }
        let (a, b) = self.ends(seg);
        let chord = self.nodes[b].pos - self.nodes[a].pos;
        let along = chord.x * self.facing.cos() + chord.y * self.facing.sin();
        if along.abs() < 1e-6 {
            return false;
        }
        (along < 0.) != backward
    }

    /// The direction the art faces once mirrored: left-right art (the usual case)
    /// mirrors in X, up-down art in Y.
    fn mirrored_facing(&self) -> f32 {
        if self.mirrors_x() { PI - self.facing } else { -self.facing }
    }

    /// Whether a flip negates scale X (art facing left or right) rather than Y.
    pub fn mirrors_x(&self) -> bool {
        self.facing.cos().abs() >= self.facing.sin().abs()
    }

    /// The rotation offset on segment `seg` at curve parameter `p`, before `follow`.
    /// Without flipping, turning accumulates from the start of the path, so a
    /// loop-the-loop turns the bone right round. With flipping, each segment starts
    /// again from the way the (possibly mirrored) art faces.
    fn heading(&self, segs: &[Segment], seg: usize, p: f32, backward: bool) -> f32 {
        let reverse = if backward { PI } else { 0. };
        if self.flip {
            let facing = if self.flips(seg, backward) { self.mirrored_facing() } else { self.facing };
            let Some(start) = segs[seg].angle(0.) else { return 0. };
            return wrap(start + reverse - facing) + segs[seg].turning(p);
        }
        let Some(first) = segs.iter().find_map(|s| s.angle(0.)) else { return 0. };
        let mut total = wrap(first - self.facing);
        let mut prev_end: Option<f32> = None;
        for (i, s) in segs.iter().enumerate().take(seg + 1) {
            // the corner between two segments
            if let (Some(end), Some(start)) = (prev_end, s.angle(0.)) {
                total += wrap(start - end);
            }
            total += s.turning(if i == seg { p } else { 1. });
            prev_end = s.angle(1.).or(prev_end);
        }
        total + reverse
    }

    /// Where the path puts its bone at layer time `t` (seconds), or `None` for a path
    /// without nodes.
    pub fn sample(&self, t: f32) -> Option<PathSample> {
        let first = self.nodes.first()?;
        let segs: Vec<Segment> = (0..self.segments()).map(|s| Segment::new(&self.nodes[self.ends(s).0], &self.nodes[self.ends(s).1])).collect();
        if segs.is_empty() {
            return Some(PathSample { pos: first.pos, scale: first.scale, rot: 0., zindex: first.zindex, flipped: false });
        }
        let (u, backward) = self.lap_time(t);

        // walk the lap: stay at a node, travel to the next
        let mut at = 0.;
        let mut zindex = None;
        for (i, node) in self.nodes.iter().enumerate() {
            zindex = node.zindex.or(zindex);
            let hold = node.hold.max(0.);
            let last = i >= segs.len();
            if u <= at + hold || last {
                // at node i: facing the way it arrived, or at the very start the way
                // it will leave (backward: the other way round)
                let leaving = i < segs.len();
                let arrived = i > 0;
                let (seg, p) = match (arrived, leaving, backward) {
                    (true, _, false) | (true, false, true) => (i - 1, 1.),
                    _ => (i.min(segs.len() - 1), 0.),
                };
                return Some(PathSample {
                    pos: node.pos,
                    scale: node.scale,
                    rot: node.follow * self.heading(&segs, seg, p, backward),
                    zindex: zindex.or_else(|| self.wrapped_zindex()),
                    flipped: self.flips(seg, backward),
                });
            }
            at += hold;
            let (_, to) = self.ends(i);
            let next = &self.nodes[to];
            let travel = next.travel.max(0.);
            if u < at + travel {
                let s = node.ease.apply((u - at) / travel);
                let p = segs[i].param(s);
                return Some(PathSample {
                    pos: segs[i].point(p),
                    scale: node.scale + (next.scale - node.scale) * s,
                    rot: (node.follow + (next.follow - node.follow) * s) * self.heading(&segs, i, p, backward),
                    zindex: zindex.or_else(|| self.wrapped_zindex()),
                    flipped: self.flips(i, backward),
                });
            }
            at += travel;
        }
        // a closed path, back at its first node
        let seg = segs.len() - 1;
        Some(PathSample {
            pos: first.pos,
            scale: first.scale,
            rot: first.follow * self.heading(&segs, seg, 1., backward),
            zindex: first.zindex.or(zindex),
            flipped: self.flips(seg, backward),
        })
    }

    /// The draw order before the first node that sets one: on a path that repeats, the
    /// one it ended the last lap with.
    fn wrapped_zindex(&self) -> Option<i32> {
        if self.repeat != PathRepeat::Loop {
            return None;
        }
        self.nodes.iter().rev().find_map(|n| n.zindex)
    }

    /// Points along the curve for drawing it: `per` for each segment, plus the end.
    pub fn outline(&self, per: usize) -> Vec<Vec2> {
        let mut out = vec![];
        for s in 0..self.segments() {
            let (a, b) = self.ends(s);
            let seg = Segment::new(&self.nodes[a], &self.nodes[b]);
            for i in 0..per {
                out.push(seg.point(i as f32 / per as f32));
            }
            if s + 1 == self.segments() {
                out.push(seg.point(1.));
            }
        }
        out
    }

    /// The point on segment `seg` at curve parameter `p`.
    pub fn point(&self, seg: usize, p: f32) -> Vec2 {
        let (a, b) = self.ends(seg);
        Segment::new(&self.nodes[a], &self.nodes[b]).point(p)
    }

    /// The segment and parameter nearest `pos`, with the distance: for inserting a node
    /// where the curve was clicked.
    pub fn nearest(&self, pos: Vec2) -> Option<(usize, f32, f32)> {
        let mut best: Option<(usize, f32, f32)> = None;
        for s in 0..self.segments() {
            let (a, b) = self.ends(s);
            let seg = Segment::new(&self.nodes[a], &self.nodes[b]);
            for i in 0..=STEPS * 4 {
                let p = i as f32 / (STEPS * 4) as f32;
                let d = dist(seg.point(p), pos);
                if best.is_none_or(|b| d < b.2) {
                    best = Some((s, p, d));
                }
            }
        }
        best
    }

    /// Insert a node on segment `seg` at parameter `p`, splitting the curve there
    /// without changing its shape, and the segment's time by distance. Returns the new
    /// node's index.
    pub fn insert(&mut self, seg: usize, p: f32) -> usize {
        let (ai, bi) = self.ends(seg);
        let (a, b) = (self.nodes[ai].clone(), self.nodes[bi].clone());
        let segment = Segment::new(&a, &b);
        let p = p.clamp(0.01, 0.99);
        // de Casteljau: both halves keep the original curve
        let [p0, p1, p2, p3] = segment.p;
        let (q0, q1, q2) = (lerp(p0, p1, p), lerp(p1, p2, p), lerp(p2, p3, p));
        let (r0, r1) = (lerp(q0, q1, p), lerp(q1, q2, p));
        let mid = lerp(r0, r1, p);
        let curved = dist(p0, p1) + dist(p2, p3) > 1e-6;
        let share = if segment.length() > 1e-6 { segment.lengths[((p * STEPS as f32).round() as usize).min(STEPS)] / segment.length() } else { p };

        self.nodes[ai].handle_out = q0 - p0;
        self.nodes[bi].handle_in = q2 - p3;
        let node = PathNode {
            pos: mid,
            handle_in: r0 - mid,
            handle_out: r1 - mid,
            kind: if curved { NodeKind::Smooth } else { NodeKind::Corner },
            travel: b.travel * share,
            hold: 0.,
            scale: a.scale + (b.scale - a.scale) * share,
            follow: a.follow + (b.follow - a.follow) * share,
            ease: a.ease,
            zindex: None,
        };
        self.nodes[bi].travel = b.travel * (1. - share);
        let at = ai + 1;
        self.nodes.insert(at, node);
        at
    }

    /// Remove node `i`, giving its travel time to the node after it.
    pub fn remove(&mut self, i: usize) {
        if i >= self.nodes.len() {
            return;
        }
        let gone = self.nodes.remove(i);
        let n = self.nodes.len();
        if n == 0 {
            return;
        }
        // the node that now follows where it was (none after the last of an open path)
        if i < n {
            if i > 0 || self.closed {
                self.nodes[i].travel += gone.travel + gone.hold;
            }
        } else if self.closed {
            self.nodes[0].travel += gone.travel + gone.hold;
        }
    }
}

/// The channels a path drives for its bone.
pub fn channels(path: &MotionPath) -> Vec<AnimElement> {
    let mut out = vec![AnimElement::PositionX, AnimElement::PositionY];
    if path.drives_scale() {
        out.extend([AnimElement::ScaleX, AnimElement::ScaleY]);
    }
    if path.drives_rot() {
        out.push(AnimElement::Rotation);
    }
    out
}

/// The value a path gives one of its bone's numeric channels, as a key would: `rest`
/// is the bone's setup. On an additive layer positions are the offset from the first
/// node, added to the setup position (which `layers::blend` then takes away again).
pub fn channel_value(path: &MotionPath, sample: &PathSample, rest: &Bone, el: &AnimElement, additive: bool) -> Option<f32> {
    use AnimElement as E;
    let origin = if additive { path.nodes.first().map_or(Vec2::default(), |n| n.pos) - rest.pos } else { Vec2::default() };
    let mirror = |x_axis: bool| if sample.flipped && path.mirrors_x() == x_axis { -1. } else { 1. };
    match el {
        E::PositionX => Some(sample.pos.x - origin.x),
        E::PositionY => Some(sample.pos.y - origin.y),
        E::ScaleX if path.drives_scale() => Some(rest.scale.x * sample.scale * mirror(true)),
        E::ScaleY if path.drives_scale() => Some(rest.scale.y * sample.scale * mirror(false)),
        E::Rotation if path.drives_rot() => Some(rest.rot + sample.rot),
        _ => None,
    }
}
