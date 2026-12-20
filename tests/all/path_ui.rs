//! The Motion Path tool on the canvas (docs/MOTION_PATH.md §5): pointer events in,
//! path edits out, through the real event loop.

use keyternity_lib::motion_path::NodeKind;
use keyternity_lib::shared::*;
use keyternity_lib::{navigation, path_ui, renderer};

const SCREEN: egui::Vec2 = egui::vec2(1000., 800.);

/// A bee at (50, 20) in an open, empty animation, with the Motion Path tool active.
fn scene() -> Shared {
    let mut s = Shared::default();
    s.armature.bones = vec![Bone { id: 0, parent_id: -1, name: "bee".into(), pos: Vec2::new(50., 20.), scale: Vec2::new(1., 1.), pivot_scale: Vec2::new(1., 1.), ..Default::default() }];
    s.armature.animated_bones = s.armature.bones.clone();
    s.armature.animations = vec![Animation { id: 0, name: "fly".into(), fps: 10, ..Default::default() }];
    s.selections.bone_idx = 0;
    s.selections.bone_ids = vec![0];
    s.selections.anim = 0;
    s.selections.anim_frame = 0;
    s.edit_mode.anim_open = true;
    s.edit_mode.tool = Tool::MotionPath;
    s.camera.window = Vec2::new(SCREEN.x, SCREEN.y);
    s.camera.zoom = 400.;
    s
}

fn world(s: &Shared, p: egui::Pos2) -> Vec2 {
    navigation::screen_to_world(&renderer::world_camera(&s.camera, &s.config), Vec2::new(p.x, p.y))
}

/// One frame of the overlay with these pointer events, then the events it raised.
fn step(s: &mut Shared, ctx: &egui::Context, events: Vec<egui::Event>) -> bool {
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)), events, ..Default::default() };
    let mut on_tool = false;
    let _ = ctx.run(input, |ctx| {
        on_tool = path_ui::overlay(ctx, &mut s.ui, &s.config, &s.camera, &s.armature, &s.selections, &s.edit_mode, &mut s.events);
    });
    while !s.events.events.is_empty() {
        #[rustfmt::skip]
        keyternity_lib::editor::iterate_events(
            &s.input, &mut s.config, &mut s.events, &mut s.camera, &mut s.edit_mode, &mut s.selections,
            &mut s.undo_states, &mut s.armature, &mut s.psd_armature, &mut s.copy_buffer, &mut s.ui, &mut s.renderer,
        );
    }
    on_tool
}

fn button(p: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }
}

fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }
}

fn click(s: &mut Shared, ctx: &egui::Context, p: egui::Pos2) {
    step(s, ctx, vec![egui::Event::PointerMoved(p)]);
    step(s, ctx, vec![button(p, true)]);
    step(s, ctx, vec![button(p, false)]);
}

fn drag(s: &mut Shared, ctx: &egui::Context, from: egui::Pos2, to: egui::Pos2) {
    step(s, ctx, vec![egui::Event::PointerMoved(from)]);
    step(s, ctx, vec![button(from, true)]);
    for i in 1..=4 {
        step(s, ctx, vec![egui::Event::PointerMoved(from + (to - from) * (i as f32 / 4.))]);
    }
    step(s, ctx, vec![button(to, false)]);
}

fn path(s: &Shared) -> keyternity_lib::motion_path::MotionPath {
    let anim = &s.armature.animations[0];
    anim.layers[anim.active_layer].paths[0].clone()
}

fn near(a: Vec2, b: Vec2) -> bool {
    (a.x - b.x).abs() < 0.5 && (a.y - b.y).abs() < 0.5
}

#[test]
fn drawing_a_path_click_by_click() {
    let mut s = scene();
    let ctx = egui::Context::default();
    let (a, b, c) = (egui::pos2(300., 300.), egui::pos2(500., 200.), egui::pos2(700., 350.));
    step(&mut s, &ctx, vec![]);
    assert!(step(&mut s, &ctx, vec![egui::Event::PointerMoved(a)]), "with nothing drawn yet, the canvas is the tool's");

    // the first click: the path starts where the bone is and goes to the click
    click(&mut s, &ctx, a);
    let p = path(&s);
    assert_eq!(s.armature.animations[0].active_layer, 1, "on a layer of its own");
    assert_eq!(p.nodes.len(), 2);
    assert!(near(p.nodes[0].pos, Vec2::new(50., 20.)) && near(p.nodes[1].pos, world(&s, a)), "{:?}", p.nodes[1].pos);
    assert_eq!(p.nodes[1].kind, NodeKind::Corner, "a plain click is a corner");

    // click and drag: a curve, with mirrored handles
    drag(&mut s, &ctx, b, b + egui::vec2(60., 0.));
    let p = path(&s);
    assert_eq!(p.nodes.len(), 3);
    assert!(near(p.nodes[2].pos, world(&s, b)));
    let pulled = world(&s, b + egui::vec2(60., 0.)) - world(&s, b);
    assert!(p.nodes[2].kind == NodeKind::Smooth && near(p.nodes[2].handle_out, pulled) && near(p.nodes[2].handle_in, Vec2::new(-pulled.x, -pulled.y)));

    click(&mut s, &ctx, c);
    assert_eq!(path(&s).nodes.len(), 4);

    // Enter finishes: the next click on empty canvas adds nothing
    step(&mut s, &ctx, vec![key(egui::Key::Enter)]);
    assert!(!s.ui.path_ui.drawing);
    click(&mut s, &ctx, egui::pos2(850., 600.));
    assert_eq!(path(&s).nodes.len(), 4);
    assert!(!step(&mut s, &ctx, vec![egui::Event::PointerMoved(egui::pos2(850., 600.))]), "empty canvas is the canvas's again");
}

#[test]
fn editing_a_path() {
    let mut s = scene();
    let ctx = egui::Context::default();
    let (a, b) = (egui::pos2(300., 300.), egui::pos2(700., 300.));
    step(&mut s, &ctx, vec![]);
    click(&mut s, &ctx, a);
    click(&mut s, &ctx, b);
    step(&mut s, &ctx, vec![key(egui::Key::Enter)]);
    assert_eq!(path(&s).nodes.len(), 3);
    let undo_steps = s.undo_states.undo_actions.len();

    // drag a node: it moves with the pointer, as one undo step
    let to = egui::pos2(320., 420.);
    drag(&mut s, &ctx, a, to);
    assert!(near(path(&s).nodes[1].pos, world(&s, to)), "{:?} against {:?}", path(&s).nodes[1].pos, world(&s, to));
    assert_eq!(s.ui.path_ui.node, Some(1));
    assert_eq!(s.undo_states.undo_actions.len(), undo_steps + 1);

    // click the line between two nodes: a node is added there
    let mid = egui::pos2(510., 360.);
    assert!(step(&mut s, &ctx, vec![egui::Event::PointerMoved(mid)]), "the curve is the tool's");
    click(&mut s, &ctx, mid);
    let p = path(&s);
    assert_eq!(p.nodes.len(), 4);
    assert!(near(p.nodes[2].pos, world(&s, mid)), "{:?}", p.nodes[2].pos);
    assert!((p.lap() - 2.).abs() < 1e-3, "the segment's second is shared between the two");

    // Delete removes the selected node
    assert_eq!(s.ui.path_ui.node, Some(2));
    step(&mut s, &ctx, vec![key(egui::Key::Delete)]);
    assert_eq!(path(&s).nodes.len(), 3);

    // double-click a corner: it becomes a curve
    let n1 = to;
    // (a moment after the clicks above, or egui counts a triple click)
    for _ in 0..50 {
        step(&mut s, &ctx, vec![egui::Event::PointerMoved(n1)]);
    }
    for _ in 0..2 {
        step(&mut s, &ctx, vec![button(n1, true)]);
        step(&mut s, &ctx, vec![button(n1, false)]);
    }
    let p = path(&s);
    assert_eq!(p.nodes[1].kind, NodeKind::Smooth);
    assert!(p.nodes[1].handle_out.x.abs() + p.nodes[1].handle_out.y.abs() > 1.);
}

#[test]
fn closing_a_path_by_clicking_its_first_node() {
    let mut s = scene();
    let ctx = egui::Context::default();
    step(&mut s, &ctx, vec![]);
    click(&mut s, &ctx, egui::pos2(300., 300.));
    click(&mut s, &ctx, egui::pos2(600., 500.));
    // the first node is the bone's own position
    let cam = renderer::world_camera(&s.camera, &s.config);
    let first = {
        let w = Vec2::new(50., 20.);
        let clip = Vec2::new((w.x - cam.pos.x) / cam.zoom * s.camera.aspect_ratio(), (w.y - cam.pos.y) / cam.zoom);
        egui::pos2((clip.x + 1.) / 2. * SCREEN.x, (1. - clip.y) / 2. * SCREEN.y)
    };
    click(&mut s, &ctx, first);
    let p = path(&s);
    assert!(p.closed && p.nodes.len() == 3 && !s.ui.path_ui.drawing);
}

#[test]
fn the_path_only_shows_in_animation_mode() {
    let mut s = scene();
    s.edit_mode.anim_open = false;
    let ctx = egui::Context::default();
    step(&mut s, &ctx, vec![]);
    click(&mut s, &ctx, egui::pos2(300., 300.));
    assert!(s.armature.animations[0].layers.is_empty(), "nothing is drawn outside Animation mode");
}

#[test]
fn retiming_on_the_timeline() {
    use keyternity_lib::motion_path::{MotionPath, PathNode};
    use path_ui::{retimed, TimeGrab};
    let node = |travel: f32| PathNode { travel, ..Default::default() };
    let p = MotionPath { nodes: vec![node(1.), node(1.), node(2.)], ..Default::default() };

    // dragging a node later: it takes longer to reach, and the rest follows
    let q = retimed(&p, &TimeGrab::Arrival(1), 0.5, false);
    assert_eq!(q.arrivals(), vec![0., 1.5, 3.5]);
    // squeezing: the next stretch gives up the time, and the end stays put
    let q = retimed(&p, &TimeGrab::Arrival(1), 0.5, true);
    assert_eq!(q.arrivals(), vec![0., 1.5, 3.]);
    // never past its neighbours
    assert_eq!(retimed(&p, &TimeGrab::Arrival(1), -5., false).nodes[1].travel, 0.);
    assert_eq!(retimed(&p, &TimeGrab::Arrival(1), 9., true).arrivals(), vec![0., 3., 3.]);

    // the first node's time is when the path starts
    assert_eq!(retimed(&p, &TimeGrab::Arrival(0), 0.75, false).start, 0.75);
    // a hold's end, and a closed path's way back
    assert_eq!(retimed(&p, &TimeGrab::Hold(1), 0.4, false).nodes[1].hold, 0.4);
    let closed = MotionPath { closed: true, ..p.clone() };
    assert_eq!(retimed(&closed, &TimeGrab::Return, 1., false).arrivals(), vec![0., 1., 3., 5.]);
}

#[test]
fn alt_dragging_a_corner_curves_it() {
    let mut s = scene();
    let ctx = egui::Context::default();
    let (a, b) = (egui::pos2(300., 300.), egui::pos2(700., 300.));
    step(&mut s, &ctx, vec![]);
    click(&mut s, &ctx, a);
    click(&mut s, &ctx, b);
    step(&mut s, &ctx, vec![key(egui::Key::Enter)]);
    assert_eq!(path(&s).nodes[1].kind, NodeKind::Corner);
    for _ in 0..50 {
        step(&mut s, &ctx, vec![egui::Event::PointerMoved(a)]);
    }

    // Alt held: dragging out of the point leaves it where it is and pulls handles
    let alt = egui::Modifiers { alt: true, ..Default::default() };
    let input = |events: Vec<egui::Event>| egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)), modifiers: alt, events, ..Default::default() };
    let to = a + egui::vec2(0., -50.);
    let mut frames = vec![vec![button(a, true)]];
    frames.extend((1..=4).map(|i| vec![egui::Event::PointerMoved(a + (to - a) * (i as f32 / 4.))]));
    frames.push(vec![button(to, false)]);
    for events in frames {
        let _ = ctx.run(input(events), |ctx| {
            path_ui::overlay(ctx, &mut s.ui, &s.config, &s.camera, &s.armature, &s.selections, &s.edit_mode, &mut s.events);
        });
        step(&mut s, &ctx, vec![]);
    }
    let p = path(&s);
    assert!(near(p.nodes[1].pos, world(&s, a)), "the point stays put");
    let pulled = world(&s, to) - world(&s, a);
    assert!(p.nodes[1].kind == NodeKind::Smooth && near(p.nodes[1].handle_out, pulled), "{:?}", p.nodes[1]);
}

#[test]
fn carrying_on_from_the_last_point() {
    let mut s = scene();
    let ctx = egui::Context::default();
    let (a, b, c, d) = (egui::pos2(300., 300.), egui::pos2(700., 300.), egui::pos2(800., 450.), egui::pos2(600., 500.));
    step(&mut s, &ctx, vec![]);
    click(&mut s, &ctx, a);
    click(&mut s, &ctx, b);
    step(&mut s, &ctx, vec![key(egui::Key::Enter)]);
    assert_eq!(path(&s).nodes.len(), 3);

    // finished, with nothing selected: a click on empty canvas adds nothing
    click(&mut s, &ctx, c);
    assert_eq!(path(&s).nodes.len(), 3);

    // select the last point, and the next clicks carry on from it
    click(&mut s, &ctx, b);
    assert_eq!(path(&s).nodes.len(), 3);
    click(&mut s, &ctx, c);
    click(&mut s, &ctx, d);
    let p = path(&s);
    assert_eq!(p.nodes.len(), 5);
    assert!(near(p.nodes[3].pos, world(&s, c)) && near(p.nodes[4].pos, world(&s, d)));

    // a point in the middle doesn't
    step(&mut s, &ctx, vec![key(egui::Key::Escape)]);
    click(&mut s, &ctx, b);
    click(&mut s, &ctx, egui::pos2(400., 600.));
    assert_eq!(path(&s).nodes.len(), 5);
}
