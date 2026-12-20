//! Motion paths (docs/MOTION_PATH.md): sampling, evaluation on a layer, and baking.

use keyternity_lib::layers;
use keyternity_lib::motion_path::*;
use keyternity_lib::shared::*;
use std::f32::consts::PI;

fn node(x: f32, y: f32, travel: f32) -> PathNode {
    PathNode { pos: Vec2::new(x, y), travel, ..Default::default() }
}

fn path(nodes: Vec<PathNode>) -> MotionPath {
    MotionPath { bone_id: 0, nodes, ..Default::default() }
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-2
}

fn at(p: &MotionPath, t: f32) -> PathSample {
    p.sample(t).unwrap()
}

fn setup() -> Vec<Bone> {
    vec![Bone { id: 0, parent_id: -1, name: "bee".into(), pos: Vec2::new(5., 5.), scale: Vec2::new(2., 2.), rot: 0.5, zindex: 1, ..Default::default() }]
}

/// a 10 fps animation with `p` on an Override layer
fn anim(p: MotionPath) -> Animation {
    let mut a = Animation { fps: 10, ..Default::default() };
    layers::set_path(&mut a, p, "bee path");
    a
}

#[test]
fn a_straight_path_is_travelled_at_constant_speed() {
    let p = path(vec![node(0., 0., 0.), node(100., 0., 2.)]);
    assert!(close(p.lap(), 2.));
    for (t, x) in [(0., 0.), (0.5, 25.), (1., 50.), (2., 100.), (9., 100.)] {
        assert!(close(at(&p, t).pos.x, x), "t {t}: {}", at(&p, t).pos.x);
    }
}

#[test]
fn handles_shape_the_route_but_not_the_speed() {
    // a strongly lopsided curve: by parameter it would rush one end
    let mut p = path(vec![node(0., 0., 0.), node(100., 0., 1.)]);
    p.nodes[0].handle_out = Vec2::new(0., 300.);
    p.nodes[1].handle_in = Vec2::new(-5., 0.);
    let n = 50;
    let pts: Vec<Vec2> = (0..=n).map(|i| at(&p, i as f32 / n as f32).pos).collect();
    let steps: Vec<f32> = pts.windows(2).map(|w| ((w[1].x - w[0].x).powi(2) + (w[1].y - w[0].y).powi(2)).sqrt()).collect();
    let mean = steps.iter().sum::<f32>() / steps.len() as f32;
    for (i, s) in steps.iter().enumerate() {
        assert!((s / mean - 1.).abs() < 0.08, "step {i}: {s} against a mean of {mean}");
    }
    assert!(pts.iter().any(|p| p.y > 50.), "it does follow the curve");
}

#[test]
fn holds_start_and_easing() {
    let mut p = path(vec![node(0., 0., 0.), node(100., 0., 1.), node(100., 100., 1.)]);
    p.start = 0.5;
    p.nodes[0].hold = 0.5;
    p.nodes[1].hold = 1.;
    // waits for `start`, then node 0's hold, travels, stays at node 1, travels on
    assert!(close(p.lap(), 3.5));
    assert_eq!(p.arrivals(), vec![0., 1.5, 3.5]);
    for (t, x, y) in [(0., 0., 0.), (0.9, 0., 0.), (1.5, 50., 0.), (2., 100., 0.), (2.9, 100., 0.), (3.5, 100., 50.), (4., 100., 100.)] {
        let s = at(&p, t);
        assert!(close(s.pos.x, x) && close(s.pos.y, y), "t {t}: {:?}", s.pos);
    }
    // easing: slow away from node 0, the same place at the halfway time for InOut
    p.nodes[0].ease = Ease::In;
    assert!(close(at(&p, 1.5).pos.x, 25.));
    p.nodes[0].ease = Ease::Out;
    assert!(close(at(&p, 1.5).pos.x, 75.));
    p.nodes[0].ease = Ease::InOut;
    assert!(close(at(&p, 1.5).pos.x, 50.) && at(&p, 1.25).pos.x < 20.);
}

#[test]
fn repeat_modes_on_open_and_closed_paths() {
    let mut p = path(vec![node(0., 0., 1.), node(100., 0., 1.)]);
    p.repeat = PathRepeat::Loop;
    assert!(close(at(&p, 0.5).pos.x, 50.) && close(at(&p, 1.5).pos.x, 50.) && close(at(&p, 2.25).pos.x, 25.));
    p.repeat = PathRepeat::PingPong;
    assert_eq!(p.cycle(), Some(2.));
    for (t, x) in [(0.25, 25.), (1., 100.), (1.25, 75.), (2., 0.), (2.25, 25.), (3.75, 25.)] {
        assert!(close(at(&p, t).pos.x, x), "ping-pong t {t}: {}", at(&p, t).pos.x);
    }

    // closed: a triangle, a second a side; node 0's travel is the way back
    let mut p = path(vec![node(0., 0., 1.), node(100., 0., 1.), node(100., 100., 1.)]);
    p.closed = true;
    assert!(close(p.lap(), 3.) && p.segments() == 3);
    p.repeat = PathRepeat::Once;
    let back = at(&p, 2.5).pos;
    assert!(close(back.x, 50.) && close(back.y, 50.), "on the closing side: {back:?}");
    assert!(close(at(&p, 3.).pos.x, 0.) && close(at(&p, 99.).pos.y, 0.), "ends where it began");
    p.repeat = PathRepeat::Loop;
    assert!(close(at(&p, 3.5).pos.x, 50.) && close(at(&p, 3.5).pos.y, 0.), "round again");
    p.repeat = PathRepeat::PingPong;
    let s = at(&p, 3.5).pos;
    assert!(close(s.x, 50.) && close(s.y, 50.), "then round the other way: {s:?}");
}

#[test]
fn scale_and_draw_order_come_from_the_nodes() {
    let mut p = path(vec![node(0., 0., 0.), node(100., 0., 1.), node(200., 0., 1.)]);
    assert!(!p.drives_scale() && !p.drives_zindex() && !p.drives_rot());
    p.nodes[1].scale = 3.;
    p.nodes[1].zindex = Some(7);
    assert!(close(at(&p, 0.5).scale, 2.) && close(at(&p, 1.).scale, 3.) && close(at(&p, 1.5).scale, 2.));
    assert_eq!(at(&p, 0.9).zindex, None, "before the node that sets it");
    assert_eq!(at(&p, 1.).zindex, Some(7));
    assert_eq!(at(&p, 1.7).zindex, Some(7), "and from then on");
    // looping, it starts a lap as it ended the last
    p.repeat = PathRepeat::Loop;
    assert_eq!(at(&p, 2.5).zindex, Some(7));
    // there and back, a stretch has one draw order both ways
    p.repeat = PathRepeat::PingPong;
    assert_eq!(at(&p, 2.5).zindex, Some(7));
    assert_eq!(at(&p, 3.5).zindex, None);
}

#[test]
fn following_the_curve() {
    // right, then up: a corner
    let mut p = path(vec![node(0., 0., 0.), node(100., 0., 1.), node(100., 100., 1.)]);
    p.nodes.iter_mut().for_each(|n| n.follow = 1.);
    assert!(p.drives_rot());
    assert!(close(at(&p, 0.5).rot, 0.) && close(at(&p, 1.5).rot, PI / 2.));
    // half follow leans half as far
    p.nodes.iter_mut().for_each(|n| n.follow = 0.5);
    assert!(close(at(&p, 1.5).rot, PI / 4.));
    // art drawn facing up is already turned a quarter
    p.nodes.iter_mut().for_each(|n| n.follow = 1.);
    p.facing = PI / 2.;
    assert!(close(at(&p, 0.5).rot, -PI / 2.) && close(at(&p, 1.5).rot, 0.));

    // a full circle (four quarter arcs, closed) turns the bone once round, no snap back
    let k = 55.2;
    let arc = |x: f32, y: f32, hx: f32, hy: f32| PathNode { pos: Vec2::new(x, y), handle_in: Vec2::new(-hx, -hy), handle_out: Vec2::new(hx, hy), kind: NodeKind::Smooth, follow: 1., ..Default::default() };
    let mut c = path(vec![arc(100., 0., 0., k), arc(0., 100., -k, 0.), arc(-100., 0., 0., -k), arc(0., -100., k, 0.)]);
    c.closed = true;
    let rots: Vec<f32> = (0..=40).map(|i| at(&c, i as f32 * 0.1).rot).collect();
    // (the direction is read across a short chord: good to a degree or so)
    assert!((rots[0] - PI / 2.).abs() < 0.03 && (rots[40] - rots[0] - 2. * PI).abs() < 0.03, "{} to {}", rots[0], rots[40]);
    assert!(rots.windows(2).all(|w| w[1] > w[0] - 1e-3 && w[1] - w[0] < 0.3), "steadily: {rots:?}");
}

#[test]
fn flipping_to_face_the_way_back() {
    // out to the right, back to the left along another route
    let mut p = path(vec![node(0., 0., 1.), node(100., 0., 1.)]);
    p.closed = true;
    p.flip = true;
    assert!(p.drives_scale() && p.mirrors_x());
    assert!(!at(&p, 0.5).flipped && at(&p, 1.5).flipped, "mirrored on the way back");
    // it changes at the node, never mid-flight
    assert!(!at(&p, 0.99).flipped && at(&p, 1.01).flipped);
    // following: mirrored art already faces left, so it isn't also turned upside down
    p.nodes.iter_mut().for_each(|n| n.follow = 1.);
    assert!(close(at(&p, 0.5).rot, 0.) && close(at(&p, 1.5).rot, 0.));

    // ping-pong: the same curve backward is the way back
    let mut p = path(vec![node(0., 0., 0.), node(100., 0., 1.)]);
    p.flip = true;
    p.repeat = PathRepeat::PingPong;
    assert!(!at(&p, 0.5).flipped && at(&p, 1.5).flipped);
}

#[test]
fn a_path_drives_its_bone_on_a_layer() {
    let mut p = path(vec![node(0., 0., 0.), node(100., 0., 1.), node(100., 50., 1.)]);
    p.nodes[2].scale = 0.5;
    p.nodes[2].zindex = Some(9);
    let a = anim(p.clone());
    assert_eq!(a.active_layer, 1, "with Base active it gets a layer of its own");
    assert_eq!(a.last_frame(), 20, "and the animation lasts as long as the path");

    let pose = |a: &Animation, f| layers::pose(a, &setup(), f)[0].clone();
    let b = pose(&a, 5);
    assert!(close(b.pos.x, 50.) && close(b.pos.y, 0.), "{:?}", b.pos);
    assert!(close(b.scale.x, 2.) && close(b.rot, 0.5) && b.zindex == 1, "setup scale × 1; rotation and order untouched");
    let b = pose(&a, 20);
    assert!(close(b.pos.y, 50.) && close(b.scale.x, 1.) && close(b.scale.y, 1.) && b.zindex == 9);

    // position keys on the same layer are ignored; other channels still play
    let mut keyed = a.clone();
    keyed.keyframes.push(Keyframe { frame: 0, bone_id: 0, element: AnimElement::PositionX, value: 999., ..Default::default() });
    keyed.keyframes.push(Keyframe { frame: 0, bone_id: 0, element: AnimElement::Rotation, value: 1.5, ..Default::default() });
    let b = pose(&keyed, 5);
    assert!(close(b.pos.x, 50.) && close(b.rot, 1.5));

    // a generator still adds on top: the bee bobs
    let mut bob = a.clone();
    bob.layers[1].generators.push(Generator { bone_id: 0, element: AnimElement::PositionY, wave: Wave::Square, amplitude: 3., period: 100., ..Default::default() });
    assert!(close(pose(&bob, 5).pos.y, 3.));

    // additive: the offset from the first node, on top of the setup position
    let mut add = a.clone();
    add.layers[1].mode = LayerMode::Additive;
    let b = pose(&add, 5);
    assert!(close(b.pos.x, 55.) && close(b.pos.y, 5.), "{:?}", b.pos);

    // on a Looped layer the layer's own time drives it
    let mut looped = a.clone();
    looped.layers[1].play = PlayMode::Looped { length: 1., speed: 1., phase: 0., free_running: false, ping_pong: false };
    looped.end_frame = 40;
    assert!(close(pose(&looped, 15).pos.x, 50.));
}

#[test]
fn baking_and_flattening_match_the_live_path() {
    let mut p = path(vec![node(0., 0., 0.), node(100., 0., 1.), node(100., 80., 1.5)]);
    p.nodes[0].handle_out = Vec2::new(30., 60.);
    p.nodes[1].handle_in = Vec2::new(-30., 40.);
    p.nodes[1].hold = 0.5;
    p.nodes[0].ease = Ease::InOut;
    p.nodes.iter_mut().for_each(|n| n.follow = 1.);
    p.nodes[2].scale = 1.5;
    p.nodes[1].zindex = Some(4);
    let a = anim(p);
    let live: Vec<Bone> = (0..=a.last_frame()).map(|f| layers::pose(&a, &setup(), f)[0].clone()).collect();
    assert_eq!(live.len(), 31);

    let same = |name: &str, other: &Animation| {
        for (f, want) in live.iter().enumerate() {
            let got = &layers::pose(other, &setup(), f as i32)[0];
            let ok = close(got.pos.x, want.pos.x) && close(got.pos.y, want.pos.y) && close(got.rot, want.rot) && close(got.scale.x, want.scale.x) && close(got.scale.y, want.scale.y) && got.zindex == want.zindex;
            assert!(ok, "{name}, frame {f}: {:?} {} {:?} {} against {:?} {} {:?} {}", got.pos, got.rot, got.scale, got.zindex, want.pos, want.rot, want.scale, want.zindex);
        }
    };

    let mut baked = a.clone();
    layers::bake_path(&mut baked, 1, 0, &setup());
    assert!(baked.layers[1].paths.is_empty() && !baked.keyframes.is_empty());
    same("baked", &baked);

    let flat = layers::flatten(&a, &setup());
    assert!(flat.layers.is_empty());
    same("flattened", &flat);
}

#[test]
fn inserting_and_removing_nodes_keeps_the_route_and_the_time() {
    let mut p = path(vec![node(0., 0., 0.), node(100., 0., 2.)]);
    p.nodes[0].handle_out = Vec2::new(20., 80.);
    p.nodes[1].handle_in = Vec2::new(-20., 80.);
    let before: Vec<Vec2> = (0..=20).map(|i| at(&p, i as f32 * 0.1).pos).collect();

    let mut q = p.clone();
    let (seg, param, d) = q.nearest(before[7]).unwrap();
    assert!(seg == 0 && d < 1.);
    let i = q.insert(seg, param);
    assert_eq!((i, q.nodes.len()), (1, 3));
    assert!(close(q.lap(), 2.), "the segment's time is shared out");
    for (k, want) in before.iter().enumerate() {
        let got = at(&q, k as f32 * 0.1).pos;
        assert!((got.x - want.x).abs() < 1.5 && (got.y - want.y).abs() < 1.5, "t {}: {got:?} against {want:?}", k as f32 * 0.1);
    }

    q.remove(1);
    assert!(q.nodes.len() == 2 && close(q.lap(), 2.), "and given back");
}

#[test]
fn paths_save_with_their_layer() {
    let mut p = path(vec![node(0., 0., 0.), node(100., 0., 1.)]);
    p.nodes[1].zindex = Some(3);
    p.repeat = PathRepeat::PingPong;
    let a = anim(p.clone());
    let json = serde_json::to_string(&a.normalized()).unwrap();
    let back: Animation = serde_json::from_str(&json).unwrap();
    assert_eq!(back.layers[1].paths, vec![p]);
    // layers without one don't mention it
    let plain = serde_json::to_string(&AnimLayer::default()).unwrap();
    assert!(!plain.contains("paths"));
}

#[test]
fn a_path_from_position_keys() {
    use keyternity_lib::utils;
    let (start_handle, end_handle) = utils::interp_preset(HandlePreset::Linear);
    let key = |element: AnimElement, frame: i32, value: f32| Keyframe { frame, bone_id: 0, element, value, start_handle, end_handle, ..Default::default() };
    use AnimElement::{PositionX, PositionY, Rotation};
    let mut a = Animation { fps: 10, ..Default::default() };
    // keyed by hand: out along X by frame 10, up by frame 30; Y unkeyed at frame 10
    a.keyframes = vec![key(PositionX, 5, 0.), key(PositionY, 5, 0.), key(PositionX, 10, 100.), key(PositionX, 30, 100.), key(PositionY, 30, 80.), key(Rotation, 0, 1.)];
    let keyed: Vec<Vec2> = [5, 10, 30].iter().map(|f| layers::pose(&a, &setup(), *f)[0].pos).collect();

    assert!(layers::path_from_keys(&mut a, 0, &setup(), "bee path"));
    assert_eq!(a.active_layer, 1);
    assert_eq!(a.layer_keys(0).len(), 1, "the position keys are gone; the rotation key stays");
    let p = &a.layers[1].paths[0];
    assert_eq!(p.nodes.len(), 3);
    assert!(close(p.start, 0.5) && close(p.nodes[1].travel, 0.5) && close(p.nodes[2].travel, 2.));
    assert_eq!(p.nodes[1].kind, NodeKind::Smooth);
    // it passes through each keyed position on its frame
    for (f, want) in [5, 10, 30].iter().zip(&keyed) {
        let got = layers::pose(&a, &setup(), *f)[0].pos;
        assert!(close(got.x, want.x) && close(got.y, want.y), "frame {f}: {got:?} against {want:?}");
    }
    // one keyed frame is no path
    let mut one = Animation { fps: 10, keyframes: vec![key(PositionX, 5, 0.)], ..Default::default() };
    assert!(!layers::path_from_keys(&mut one, 0, &setup(), "x"));
}
