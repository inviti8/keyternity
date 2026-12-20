//! The Motion Path tool (docs/MOTION_PATH.md §5): drawing and editing a bone's path
//! on the canvas, and its section of the bone panel.
//!
//! The path is drawn whenever its bone is selected in Animation mode; it's edited
//! with the Motion Path tool. Every edit goes out as one `SetPath` event carrying the
//! whole path, so undo is a step per drag.

use crate::camera_ui::View;
use crate::motion_path::{Ease, MotionPath, NodeKind, PathNode, PathRepeat};
use crate::shared::*;
use crate::{layers, renderer, utils};

/// What the pointer holds while dragging on a path.
#[derive(Clone, PartialEq, Debug)]
pub enum Grab {
    Node(usize),
    HandleIn(usize),
    HandleOut(usize),
    /// a node just placed: dragging pulls its handles out
    NewNode(usize),
}

#[derive(Clone, Debug)]
pub struct PathDrag {
    pub grab: Grab,
    /// the path when the drag began
    pub start: MotionPath,
    /// the pointer when the drag began, in the path's space
    pub from: Vec2,
    pub moved: bool,
}

/// The tool's state between frames.
#[derive(Clone, Default, Debug)]
pub struct PathUi {
    /// the selected node
    pub node: Option<usize>,
    pub drag: Option<PathDrag>,
    /// clicks add nodes to the end of the path
    pub drawing: bool,
    /// the bone the state is about; it resets when another is selected
    pub bone_id: i32,
    /// a panel field is being dragged (one undo step per drag)
    pub field_dragging: bool,
    /// a node or a hold being dragged on the timeline
    pub time_drag: Option<TimeDrag>,
}

/// What's dragged on a path's timeline row.
#[derive(Clone, PartialEq, Debug)]
pub enum TimeGrab {
    /// a node's arrival; node 0's is the path's start
    Arrival(usize),
    /// a closed path getting back to its first node
    Return,
    /// the end of a node's hold
    Hold(usize),
}

#[derive(Clone, Debug)]
pub struct TimeDrag {
    pub grab: TimeGrab,
    pub start: MotionPath,
    /// the frame under the pointer when the drag began
    pub from: f32,
    pub moved: bool,
}

/// A path with one of its times dragged by `dt` seconds. Later nodes keep their own
/// times, so they move along with it; with `squeeze` the next stretch gives up the
/// time instead, and nothing after it moves.
pub fn retimed(start: &MotionPath, grab: &TimeGrab, dt: f32, squeeze: bool) -> MotionPath {
    let mut path = start.clone();
    let n = path.nodes.len();
    match *grab {
        TimeGrab::Arrival(0) => path.start = (start.start + dt).max(0.),
        TimeGrab::Arrival(i) if i < n => {
            let mut dt = dt.max(-start.nodes[i].travel);
            // the stretch after this node, if there is one to take the time from
            let next = if i + 1 < n { Some(i + 1) } else if start.closed { Some(0) } else { None };
            if let Some(next) = next.filter(|_| squeeze) {
                dt = dt.min(start.nodes[next].travel);
                path.nodes[next].travel = start.nodes[next].travel - dt;
            }
            path.nodes[i].travel = start.nodes[i].travel + dt;
        }
        TimeGrab::Return if n > 0 => path.nodes[0].travel = (start.nodes[0].travel + dt).max(0.),
        TimeGrab::Hold(i) if i < n => path.nodes[i].hold = (start.nodes[i].hold + dt).max(0.),
        _ => {}
    }
    path
}

/// A layer's motion paths on its row of the timeline (docs/MOTION_PATH.md §5.3):
/// a diamond where each node is reached, a bar while it holds. The selected bone's
/// path can be retimed by dragging; `x_of` and `frame_at` map frames and screen x.
pub fn timeline_row(
    ui: &mut egui::Ui,
    shared_ui: &mut crate::Ui,
    anim: &Animation,
    layer: usize,
    selected_bone: Option<i32>,
    graph: egui::Rect,
    x_of: &dyn Fn(f32) -> f32,
    frame_at: &dyn Fn(f32) -> f32,
    events: &mut EventState,
) {
    let fps = anim.fps.max(1) as f32;
    let painter = ui.painter_at(graph);
    let cy = graph.center().y;
    let (down, alt) = ui.input(|i| (i.pointer.primary_down(), i.modifiers.alt));
    if !down {
        shared_ui.path_ui.time_drag = None;
    }
    for path in &anim.layers[layer].paths {
        let mine = selected_bone == Some(path.bone_id);
        let fade = if mine { 1. } else { 0.45 };
        let arrivals = path.arrivals();
        let x_at = |secs: f32| x_of((path.start + secs) * fps);

        // travel: a line from leaving one node to reaching the next
        for (i, t) in arrivals.iter().enumerate().skip(1) {
            let left = arrivals[i - 1] + path.nodes[i - 1].hold.max(0.);
            painter.hline(x_at(left)..=x_at(*t), cy, egui::Stroke::new(1.5, egui::Color32::from_rgb(120, 200, 255).gamma_multiply(0.7 * fade)));
        }
        // later passes, faintly
        if let Some(cycle) = path.cycle().filter(|c| *c * fps >= 1.) {
            let back = path.repeat == PathRepeat::PingPong;
            let mut k = 1;
            while x_at((k - 1) as f32 * cycle) < graph.right() && k < 500 {
                let at = k as f32 * cycle;
                for (i, t) in arrivals.iter().enumerate().take(path.nodes.len()) {
                    let faint = node_color(path, i).gamma_multiply(0.3 * fade);
                    diamond(&painter, egui::pos2(x_at(at + t), cy), 3.5, faint, false);
                    // a ping-pong passes each node again on its way back
                    if back {
                        diamond(&painter, egui::pos2(x_at(at - t - path.nodes[i].hold.max(0.)), cy), 3.5, faint, false);
                    }
                }
                k += 1;
            }
        }

        let mut grabs: Vec<(TimeGrab, egui::Rect, String)> = vec![];
        for (i, node) in path.nodes.iter().enumerate() {
            let x = x_at(arrivals[i]);
            let color = node_color(path, i).gamma_multiply(fade);
            if node.hold > 0. {
                let end = x_at(arrivals[i] + node.hold);
                painter.rect_filled(egui::Rect::from_x_y_ranges(x..=end, cy - 3.0..=cy + 3.), 2., color.gamma_multiply(0.55));
                grabs.push((TimeGrab::Hold(i), egui::Rect::from_center_size(egui::pos2(end, cy), egui::vec2(8., graph.height())), format!("{:.2} s", node.hold)));
            }
            let selected = mine && shared_ui.path_ui.node == Some(i);
            diamond(&painter, egui::pos2(x, cy), if selected { 6. } else { 5. }, color, selected);
            let tip = if i == 0 { format!("{:.2} s", path.start) } else { format!("{:.2} s", node.travel) };
            grabs.push((TimeGrab::Arrival(i), egui::Rect::from_center_size(egui::pos2(x, cy), egui::vec2(12., graph.height())), tip));
        }
        if path.closed && arrivals.len() > path.nodes.len() {
            let x = x_at(arrivals[path.nodes.len()]);
            painter.circle_stroke(egui::pos2(x, cy), 4.5, egui::Stroke::new(1.5, GREEN.gamma_multiply(fade)));
            grabs.push((TimeGrab::Return, egui::Rect::from_center_size(egui::pos2(x, cy), egui::vec2(12., graph.height())), format!("{:.2} s", path.nodes[0].travel)));
        }
        if !mine {
            continue;
        }

        // retiming: whole frames, one undo step per drag
        if let Some(drag) = shared_ui.path_ui.time_drag.clone() {
            if let Some(p) = ui.input(|i| i.pointer.latest_pos()) {
                let frames = (frame_at(p.x) - drag.from).round();
                let new = retimed(&drag.start, &drag.grab, frames / fps, alt);
                if new != *path {
                    events.set_path(&new, !drag.moved);
                    if let Some(d) = shared_ui.path_ui.time_drag.as_mut() {
                        d.moved = true;
                    }
                }
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
            continue;
        }
        // holds are listed before their node, and so win where the two overlap
        for (k, (grab, rect, tip)) in grabs.into_iter().enumerate() {
            let id = ui.id().with(("path_time", layer, path.bone_id, k));
            let resp = ui.interact(rect.intersect(graph), id, egui::Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::ResizeHorizontal).on_hover_text(tip);
            let node = match grab {
                TimeGrab::Arrival(i) | TimeGrab::Hold(i) => i,
                TimeGrab::Return => 0,
            };
            if resp.clicked() || resp.drag_started() {
                shared_ui.path_ui.node = Some(node);
            }
            if resp.drag_started() {
                let from = ui.input(|i| i.pointer.press_origin()).map_or(rect.center().x, |p| p.x);
                shared_ui.path_ui.time_drag = Some(TimeDrag { grab, start: path.clone(), from: frame_at(from), moved: false });
                break;
            }
        }
    }
}

/// A bone's parent space on the canvas: paths are in it, as positions are.
#[derive(Clone, Copy)]
struct Space {
    pos: Vec2,
    rot: f32,
    scale: Vec2,
}

impl Space {
    const WORLD: Space = Space { pos: Vec2 { x: 0., y: 0. }, rot: 0., scale: Vec2 { x: 1., y: 1. } };

    fn vec_out(&self, v: Vec2) -> Vec2 {
        utils::rotate(&(v * self.scale), self.rot)
    }
    fn out(&self, p: Vec2) -> Vec2 {
        self.vec_out(p) + self.pos
    }
    fn vec_in(&self, v: Vec2) -> Vec2 {
        let v = utils::rotate(&v, -self.rot);
        let safe = |s: f32| if s.abs() < 1e-6 { 1. } else { s };
        Vec2::new(v.x / safe(self.scale.x), v.y / safe(self.scale.y))
    }
    fn to_local(&self, p: Vec2) -> Vec2 {
        self.vec_in(p - self.pos)
    }
}

/// The selected bone's path on the active layer, with what's needed to edit it.
struct Target<'a> {
    bone: &'a Bone,
    anim: &'a Animation,
    path: Option<&'a MotionPath>,
    /// the bone's position this frame, in its parent space
    local_pos: Vec2,
    space: Space,
}

fn target<'a>(armature: &'a Armature, selections: &SelectionState, edit_mode: &EditMode) -> Option<Target<'a>> {
    if !edit_mode.anim_open {
        return None;
    }
    let bone = armature.sel_bone(selections)?;
    let anim = armature.animations.get(selections.anim)?;
    let path = layers::path_layer(anim, bone.id).and_then(|i| anim.layers[i].paths.iter().find(|p| p.bone_id == bone.id));

    let ctx = layers::Ctx { anims: &armature.animations, clock: None };
    let local = layers::pose_in(anim, &ctx, &armature.bones, selections.anim_frame);
    let mut world = local.clone();
    renderer::construction(&mut world, &local);
    let local_pos = local.iter().find(|b| b.id == bone.id).map_or(bone.pos, |b| b.pos);
    let space = world.iter().find(|b| b.id == bone.parent_id).map_or(Space::WORLD, |p| Space { pos: p.pos, rot: p.rot, scale: p.scale });
    Some(Target { bone, anim, path, local_pos, space })
}

const NODE: f32 = 6.;
const GREEN: egui::Color32 = egui::Color32::from_rgb(90, 210, 110);
const RED: egui::Color32 = egui::Color32::from_rgb(235, 95, 85);
const YELLOW: egui::Color32 = egui::Color32::from_rgb(240, 200, 70);

fn node_color(path: &MotionPath, i: usize) -> egui::Color32 {
    if i == 0 {
        GREEN
    } else if i + 1 == path.nodes.len() && !path.closed {
        RED
    } else {
        YELLOW
    }
}

fn diamond(painter: &egui::Painter, at: egui::Pos2, r: f32, fill: egui::Color32, selected: bool) {
    let pts = vec![at + egui::vec2(0., -r), at + egui::vec2(r, 0.), at + egui::vec2(0., r), at + egui::vec2(-r, 0.)];
    let stroke = if selected { egui::Stroke::new(2., egui::Color32::WHITE) } else { egui::Stroke::new(1., egui::Color32::BLACK) };
    painter.add(egui::Shape::convex_polygon(pts, fill, stroke));
}

/// A new node after `last`, with its settings carried on.
fn node_after(last: Option<&PathNode>, pos: Vec2) -> PathNode {
    PathNode { pos, scale: last.map_or(1., |n| n.scale), follow: last.map_or(0., |n| n.follow), ..Default::default() }
}

/// Apply a drag to the path it began on.
fn dragged(drag: &PathDrag, at: Vec2, break_handles: bool) -> MotionPath {
    let mut path = drag.start.clone();
    let delta = at - drag.from;
    match drag.grab {
        Grab::Node(i) => path.nodes[i].pos = drag.start.nodes[i].pos + delta,
        Grab::NewNode(i) => {
            // pulling out of a new node makes it a curve
            let n = &mut path.nodes[i];
            n.handle_out = at - n.pos;
            n.handle_in = Vec2::new(-n.handle_out.x, -n.handle_out.y);
            n.kind = NodeKind::Smooth;
        }
        Grab::HandleIn(i) | Grab::HandleOut(i) => {
            let out = drag.grab == Grab::HandleOut(i);
            let n = &mut path.nodes[i];
            let moved = if out { drag.start.nodes[i].handle_out } else { drag.start.nodes[i].handle_in } + delta;
            if break_handles || n.kind == NodeKind::Corner {
                n.kind = NodeKind::Cusp;
            }
            let mirrored = Vec2::new(-moved.x, -moved.y);
            match (out, n.kind == NodeKind::Smooth) {
                (true, smooth) => {
                    n.handle_out = moved;
                    if smooth {
                        n.handle_in = mirrored;
                    }
                }
                (false, smooth) => {
                    n.handle_in = moved;
                    if smooth {
                        n.handle_out = mirrored;
                    }
                }
            }
        }
    }
    path
}

/// Change a node's kind, giving it handles (along the line between its neighbours) or
/// taking them away.
fn set_kind(path: &mut MotionPath, i: usize, kind: NodeKind) {
    let n = path.nodes.len();
    let prev = if i > 0 { Some(i - 1) } else if path.closed { Some(n - 1) } else { None };
    let next = if i + 1 < n { Some(i + 1) } else if path.closed { Some(0) } else { None };
    let here = path.nodes[i].pos;
    let a = prev.map_or(here, |p| path.nodes[p].pos);
    let b = next.map_or(here, |p| path.nodes[p].pos);
    let node = &mut path.nodes[i];
    match kind {
        NodeKind::Corner => {
            node.handle_in = Vec2::default();
            node.handle_out = Vec2::default();
        }
        NodeKind::Smooth => {
            let has = node.handle_out.x.abs() + node.handle_out.y.abs() > 1e-4;
            if !has {
                node.handle_out = (b - a) / 6.;
            }
            node.handle_in = Vec2::new(-node.handle_out.x, -node.handle_out.y);
        }
        NodeKind::Cusp => {
            if node.handle_out.x.abs() + node.handle_out.y.abs() + node.handle_in.x.abs() + node.handle_in.y.abs() < 1e-4 {
                node.handle_out = (b - here) / 3.;
                node.handle_in = (a - here) / 3.;
            }
        }
    }
    node.kind = kind;
}

/// Draw the selected bone's motion path on the canvas, and edit it with the Motion
/// Path tool. Returns whether the pointer is the tool's, so the canvas leaves clicks
/// alone.
pub fn overlay(
    ctx: &egui::Context,
    shared_ui: &mut crate::Ui,
    config: &Config,
    camera: &Camera,
    armature: &Armature,
    selections: &SelectionState,
    edit_mode: &EditMode,
    events: &mut EventState,
) -> bool {
    let Some(t) = target(armature, selections, edit_mode) else {
        shared_ui.path_ui = PathUi::default();
        return false;
    };
    let tool = edit_mode.tool == Tool::MotionPath;
    let hints = [shared_ui.loc("motion_path.hint_start"), shared_ui.loc("motion_path.hint_drawing"), shared_ui.loc("motion_path.hint_edit"), shared_ui.loc("motion_path.hint_continue")];
    let ui = &mut shared_ui.path_ui;
    if ui.bone_id != t.bone.id {
        *ui = PathUi { bone_id: t.bone.id, ..Default::default() };
    }
    if !tool {
        ui.drawing = false;
        ui.drag = None;
    }
    if ui.node.is_some_and(|i| t.path.is_none_or(|p| i >= p.nodes.len())) {
        ui.node = None;
    }
    if t.path.is_none() && !tool {
        return false;
    }

    let canvas = ctx.available_rect();
    let view = View::new(ctx, camera, config);
    let to_pt = |p: Vec2| view.to_pt(t.space.out(p));
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Background, egui::Id::new("motion_path"))).with_clip_rect(canvas);
    let accent: egui::Color32 = config.colors.light_accent.into();
    let text: egui::Color32 = config.colors.text.into();

    // the curve, a dot per frame along it (their spacing is the speed), and the nodes
    if let Some(path) = t.path {
        let line: Vec<egui::Pos2> = path.outline(24).into_iter().map(to_pt).collect();
        if line.len() > 1 {
            painter.add(egui::Shape::line(line.clone(), egui::Stroke::new(4., egui::Color32::from_black_alpha(110))));
            painter.add(egui::Shape::line(line, egui::Stroke::new(2., egui::Color32::from_rgb(120, 200, 255))));
        }
        let fps = t.anim.fps.max(1) as f32;
        let frames = ((path.lap() * fps).ceil() as i32).clamp(0, 2000);
        for f in 0..=frames {
            if let Some(s) = path.sample(path.start + f as f32 / fps) {
                painter.circle_filled(to_pt(s.pos), 1.8, egui::Color32::WHITE);
            }
        }
        if let Some(i) = ui.node.filter(|_| tool) {
            let n = &path.nodes[i];
            let at = to_pt(n.pos);
            for h in [n.handle_in, n.handle_out] {
                if h.x.abs() + h.y.abs() > 1e-4 {
                    let hp = to_pt(n.pos + h);
                    painter.line_segment([at, hp], egui::Stroke::new(1., text.gamma_multiply(0.7)));
                    painter.circle(hp, 4., accent, egui::Stroke::new(1., egui::Color32::BLACK));
                }
            }
        }
        for (i, n) in path.nodes.iter().enumerate() {
            let at = to_pt(n.pos);
            let selected = ui.node == Some(i) && tool;
            if n.hold > 0. {
                painter.circle_stroke(at, NODE + 5., egui::Stroke::new(1.5, node_color(path, i)));
            }
            diamond(&painter, at, if selected { NODE + 2. } else { NODE }, node_color(path, i), selected);
        }
    }
    if !tool {
        return false;
    }

    // what clicking will do
    let starting = t.path.is_none();
    // with the end of an open path selected, clicking empty canvas carries on from it
    let at_end = !ui.drawing && t.path.is_some_and(|p| !p.closed && ui.node == Some(p.nodes.len() - 1));
    let hint = &hints[if starting { 0 } else if ui.drawing { 1 } else if at_end { 3 } else { 2 }];
    painter.text(canvas.center_top() + egui::vec2(0., 14.), egui::Align2::CENTER_TOP, hint, egui::FontId::proportional(13.), text);

    let (pointer, pressed, down, double, alt) = ctx.input(|i| {
        (i.pointer.hover_pos(), i.pointer.primary_pressed(), i.pointer.primary_down(), i.pointer.button_double_clicked(egui::PointerButton::Primary), i.modifiers.alt)
    });
    let typing = ctx.wants_keyboard_input();

    // finishing a drawing, and deleting the selected node
    if (ui.drawing || at_end) && !typing && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter) || i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
        // (and nothing stays selected, or the next click would carry on drawing)
        ui.drawing = false;
        ui.node = None;
        return true;
    }
    if let (Some(i), Some(path)) = (ui.node, t.path) {
        let delete = !typing && ui.drag.is_none() && ctx.input_mut(|inp| inp.consume_key(egui::Modifiers::NONE, egui::Key::Delete) || inp.consume_key(egui::Modifiers::NONE, egui::Key::Backspace));
        if delete {
            let mut new = path.clone();
            new.remove(i);
            if new.nodes.len() < 2 {
                events.delete_path(t.bone.id);
            } else {
                new.closed &= new.nodes.len() > 2;
                events.set_path(&new, true);
            }
            ui.node = None;
            ui.drawing = false;
            return true;
        }
    }

    if !down {
        ui.drag = None;
    }
    if let (Some(drag), Some(pt)) = (ui.drag.as_mut(), pointer) {
        let at = t.space.to_local(view.to_world(pt));
        let far = (at - drag.from).x.abs() + (at - drag.from).y.abs() > 1e-3;
        // a new node only grows handles once the pointer has really been dragged
        let pulled = match drag.grab {
            Grab::NewNode(i) => to_pt(drag.start.nodes[i].pos).distance(pt) > 4.,
            _ => far,
        };
        if pulled {
            let new = dragged(drag, at, alt);
            if t.path != Some(&new) {
                events.set_path(&new, !drag.moved);
                drag.moved = true;
            }
        }
        ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
        return true;
    }

    let right_down = ctx.input(|i| i.pointer.secondary_down() || i.pointer.middle_down());
    let usable = !ctx.is_pointer_over_area() && ctx.dragged_id().is_none() && !right_down;
    let Some(pt) = pointer.filter(|pt| usable && canvas.contains(*pt)) else { return false };
    let at = t.space.to_local(view.to_world(pt));

    // what's under the pointer: a handle of the selected node, a node, the curve
    let mut hit: Option<Grab> = None;
    let mut on_curve: Option<(usize, f32)> = None;
    if let Some(path) = t.path {
        if let Some(i) = ui.node {
            let n = &path.nodes[i];
            for (h, grab) in [(n.handle_out, Grab::HandleOut(i)), (n.handle_in, Grab::HandleIn(i))] {
                if h.x.abs() + h.y.abs() > 1e-4 && to_pt(n.pos + h).distance(pt) < 8. {
                    hit = Some(grab);
                    break;
                }
            }
        }
        if hit.is_none() {
            let near = path.nodes.iter().enumerate().map(|(i, n)| (i, to_pt(n.pos).distance(pt))).filter(|(_, d)| *d < NODE + 4.);
            hit = near.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| Grab::Node(i));
        }
        if hit.is_none() {
            if let Some((seg, p, _)) = path.nearest(at) {
                if to_pt(path.point(seg, p)).distance(pt) < 6. {
                    on_curve = Some((seg, p));
                }
            }
        }
    }

    // drawing: every click adds a node, until the first node or the last one is clicked
    let resume = at_end && hit.is_none() && on_curve.is_none();
    if starting || ui.drawing || resume {
        ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
        if !pressed {
            return true;
        }
        let Some(path) = t.path else {
            // the first node is where the bone is; the click is the second
            let first = PathNode { pos: t.local_pos, ..Default::default() };
            let new = MotionPath { bone_id: t.bone.id, nodes: vec![first.clone(), node_after(Some(&first), at)], ..Default::default() };
            ui.node = Some(1);
            ui.drawing = true;
            ui.drag = Some(PathDrag { grab: Grab::NewNode(1), start: new.clone(), from: at, moved: true });
            events.set_path(&new, true);
            return true;
        };
        let last = path.nodes.len() - 1;
        match hit {
            Some(Grab::Node(0)) if path.nodes.len() > 2 => {
                let mut new = path.clone();
                new.closed = true;
                events.set_path(&new, true);
                ui.drawing = false;
                ui.node = Some(0);
            }
            Some(Grab::Node(i)) if i == last => {
                ui.drawing = false;
                ui.node = None;
            }
            _ => {
                ui.drawing = true;
                let mut new = path.clone();
                new.nodes.push(node_after(path.nodes.last(), at));
                let i = new.nodes.len() - 1;
                ui.node = Some(i);
                ui.drag = Some(PathDrag { grab: Grab::NewNode(i), start: new.clone(), from: at, moved: true });
                events.set_path(&new, true);
            }
        }
        return true;
    }

    let Some(path) = t.path else { return false };
    match (&hit, on_curve) {
        (Some(grab), _) => {
            ctx.set_cursor_icon(egui::CursorIcon::Grab);
            let i = match grab {
                Grab::Node(i) | Grab::HandleIn(i) | Grab::HandleOut(i) | Grab::NewNode(i) => *i,
            };
            if double && matches!(grab, Grab::Node(_)) {
                // corner → smooth → cusp → corner
                let mut new = path.clone();
                let next = match path.nodes[i].kind {
                    NodeKind::Corner => NodeKind::Smooth,
                    NodeKind::Smooth => NodeKind::Cusp,
                    NodeKind::Cusp => NodeKind::Corner,
                };
                set_kind(&mut new, i, next);
                events.set_path(&new, true);
                ui.drag = None;
            } else if pressed {
                ui.node = Some(i);
                // Alt-drag out of a point pulls curve handles from it
                let grab = if alt && matches!(grab, Grab::Node(_)) { Grab::NewNode(i) } else { grab.clone() };
                ui.drag = Some(PathDrag { grab, start: path.clone(), from: at, moved: false });
            }
            true
        }
        (None, Some((seg, p))) => {
            ctx.set_cursor_icon(egui::CursorIcon::Copy);
            if pressed {
                let mut new = path.clone();
                let i = new.insert(seg, p);
                ui.node = Some(i);
                ui.drag = Some(PathDrag { grab: Grab::Node(i), start: new.clone(), from: at, moved: true });
                events.set_path(&new, true);
            }
            true
        }
        (None, None) => {
            if pressed {
                ui.node = None;
            }
            false
        }
    }
}

/// The Motion Path section of the bone panel: the path's settings, and the selected
/// node's.
pub fn panel(ui: &mut egui::Ui, shared_ui: &mut crate::Ui, armature: &Armature, selections: &SelectionState, edit_mode: &EditMode, events: &mut EventState) {
    let Some(t) = target(armature, selections, edit_mode) else { return };
    let loc = |key: &str| shared_ui.loc(&format!("motion_path.{key}"));
    let Some(path) = t.path else {
        if edit_mode.tool == Tool::MotionPath {
            ui.heading(loc("heading"));
            ui.label(loc("hint_start"));
            // an animation already keyed by hand: join its position keys up
            let keyed = t.anim.keyframes.iter().filter(|k| k.bone_id == t.bone.id && matches!(k.element, AnimElement::PositionX | AnimElement::PositionY));
            let mut frames: Vec<i32> = keyed.map(|k| k.frame).collect();
            frames.dedup();
            if frames.len() > 1 && ui.button(loc("from_keys")).on_hover_text(loc("from_keys_desc")).clicked() {
                events.path_from_keys(t.bone.id);
            }
        }
        return;
    };
    let mut new = path.clone();
    let mut edited = false;
    // a drag is one undo step: it starts when the value is first grabbed
    let mut step = false;
    let mut dragging = shared_ui.path_ui.field_dragging;
    let mut extend = false;
    let sel_node = shared_ui.path_ui.node;
    let mut track = |r: &egui::Response, edited: &mut bool, step: &mut bool| {
        if r.drag_started() {
            dragging = false;
        }
        if r.changed() {
            *edited = true;
            *step |= !dragging;
            dragging = r.dragged();
        }
        if r.drag_stopped() {
            dragging = false;
        }
    };

    ui.heading(loc("heading"));
    egui::Grid::new("motion_path_settings").num_columns(2).show(ui, |ui| {
        ui.label(loc("repeat")).on_hover_text(loc("repeat_desc"));
        egui::ComboBox::from_id_salt("path_repeat").selected_text(loc(&format!("repeat_{:?}", new.repeat).to_lowercase())).show_ui(ui, |ui| {
            for r in [PathRepeat::Once, PathRepeat::Loop, PathRepeat::PingPong] {
                let label = loc(&format!("repeat_{r:?}").to_lowercase());
                if ui.selectable_value(&mut new.repeat, r, label).changed() {
                    (edited, step) = (true, true);
                }
            }
        });
        ui.end_row();

        ui.label(loc("closed")).on_hover_text(loc("closed_desc"));
        let r = ui.add_enabled(new.nodes.len() > 2, egui::Checkbox::without_text(&mut new.closed));
        track(&r, &mut edited, &mut step);
        ui.end_row();

        ui.label(loc("start")).on_hover_text(loc("start_desc"));
        let r = ui.add(egui::DragValue::new(&mut new.start).range(0.0..=600.).speed(0.01).suffix(" s").max_decimals(2));
        track(&r, &mut edited, &mut step);
        ui.end_row();

        ui.label(loc("flip")).on_hover_text(loc("flip_desc"));
        let r = ui.checkbox(&mut new.flip, "");
        track(&r, &mut edited, &mut step);
        ui.end_row();

        ui.label(loc("facing")).on_hover_text(loc("facing_desc"));
        let mut degrees = new.facing.to_degrees();
        let r = ui.add(egui::DragValue::new(&mut degrees).speed(1.).suffix("°").max_decimals(0));
        if r.changed() {
            new.facing = degrees.to_radians();
        }
        track(&r, &mut edited, &mut step);
        ui.end_row();

        ui.label(loc("length"));
        ui.label(format!("{:.2} s", new.lap()));
        ui.end_row();
    });

    // a lap that doesn't fit the animation shows a seam when it restarts
    let fps = t.anim.fps.max(1) as f32;
    let secs = t.anim.last_frame() as f32 / fps;
    if let Some(cycle) = new.cycle().filter(|c| *c > 0.) {
        let laps = (secs - new.start) / cycle;
        if (laps - laps.round()).abs() > 0.02 || laps < 0.5 {
            let msg = loc("seam").replace("$lap", &format!("{cycle:.2}")).replace("$anim", &format!("{secs:.2}"));
            ui.colored_label(egui::Color32::from_rgb(230, 180, 80), msg);
            if ui.button(loc("fit")).on_hover_text(loc("fit_desc")).clicked() {
                let end = ((new.start + cycle * laps.round().max(1.)) * fps).round() as i32;
                events.set_anim_end(end);
            }
        }
    }

    ui.horizontal_wrapped(|ui| {
        if edit_mode.tool == Tool::MotionPath && !new.closed && ui.button(loc("extend")).on_hover_text(loc("extend_desc")).clicked() {
            extend = true;
        }
        if ui.button(loc("bake")).on_hover_text(loc("bake_desc")).clicked() {
            events.bake_path(t.bone.id);
        }
        if ui.button(loc("remove")).clicked() {
            events.delete_path(t.bone.id);
        }
    });

    if let Some(i) = sel_node.filter(|i| *i < new.nodes.len()) {
        ui.add_space(8.);
        ui.strong(loc("node").replace("$n", &(i + 1).to_string()).replace("$of", &new.nodes.len().to_string()));
        let has_travel = i > 0 || new.closed;
        let node = &mut new.nodes[i];
        let mut kind = node.kind;
        egui::Grid::new("motion_path_node").num_columns(2).show(ui, |ui| {
            ui.label(loc("travel")).on_hover_text(loc("travel_desc"));
            let r = ui.add_enabled(has_travel, egui::DragValue::new(&mut node.travel).range(0.0..=600.).speed(0.01).suffix(" s").max_decimals(2));
            track(&r, &mut edited, &mut step);
            ui.end_row();

            ui.label(loc("hold")).on_hover_text(loc("hold_desc"));
            let r = ui.add(egui::DragValue::new(&mut node.hold).range(0.0..=600.).speed(0.01).suffix(" s").max_decimals(2));
            track(&r, &mut edited, &mut step);
            ui.end_row();

            ui.label(loc("scale")).on_hover_text(loc("scale_desc"));
            let r = ui.add(egui::DragValue::new(&mut node.scale).range(0.0..=100.).speed(0.01).prefix("×").max_decimals(2));
            track(&r, &mut edited, &mut step);
            ui.end_row();

            ui.label(loc("follow")).on_hover_text(loc("follow_desc"));
            let r = ui.add(egui::DragValue::new(&mut node.follow).range(-1.0..=1.).speed(0.01).max_decimals(2));
            track(&r, &mut edited, &mut step);
            ui.end_row();

            ui.label(loc("ease")).on_hover_text(loc("ease_desc"));
            egui::ComboBox::from_id_salt("path_ease").selected_text(loc(&format!("ease_{:?}", node.ease).to_lowercase())).show_ui(ui, |ui| {
                for e in [Ease::Linear, Ease::In, Ease::Out, Ease::InOut] {
                    let label = loc(&format!("ease_{e:?}").to_lowercase());
                    if ui.selectable_value(&mut node.ease, e, label).changed() {
                        (edited, step) = (true, true);
                    }
                }
            });
            ui.end_row();

            ui.label(loc("zindex")).on_hover_text(loc("zindex_desc"));
            ui.horizontal(|ui| {
                let mut on = node.zindex.is_some();
                if ui.checkbox(&mut on, "").changed() {
                    node.zindex = on.then_some(t.bone.zindex);
                    (edited, step) = (true, true);
                }
                if let Some(z) = node.zindex.as_mut() {
                    let r = ui.add(egui::DragValue::new(z).speed(0.1));
                    track(&r, &mut edited, &mut step);
                }
            });
            ui.end_row();

            ui.label(loc("kind")).on_hover_text(loc("kind_desc"));
            egui::ComboBox::from_id_salt("path_kind").selected_text(loc(&format!("kind_{kind:?}").to_lowercase())).show_ui(ui, |ui| {
                for k in [NodeKind::Corner, NodeKind::Smooth, NodeKind::Cusp] {
                    let label = loc(&format!("kind_{k:?}").to_lowercase());
                    ui.selectable_value(&mut kind, k, label);
                }
            });
            ui.end_row();
        });
        if kind != new.nodes[i].kind {
            set_kind(&mut new, i, kind);
            (edited, step) = (true, true);
        }
    } else if edit_mode.tool == Tool::MotionPath {
        ui.add_space(4.);
        ui.label(loc("pick_node"));
    } else {
        ui.add_space(4.);
        ui.label(loc("use_tool"));
    }

    shared_ui.path_ui.field_dragging = dragging;
    shared_ui.path_ui.drawing |= extend;
    if edited && new != *path {
        events.set_path(&new, step);
    }
}
