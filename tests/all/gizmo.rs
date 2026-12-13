//! The transform gizmo on the selected bone: which handle the cursor is on, and that a
//! drag from an arrow or a box edits that axis alone.

use keyternity_lib::editor;
use keyternity_lib::renderer::{edit_bone, gizmo_pick};
use keyternity_lib::shared::*;

const R: f32 = 0.08;

fn pick(x: f32, y: f32) -> Option<GizmoHandle> {
    gizmo_pick(Vec2::new(x, y), R, 0., Vec2::new(1., 1.))
}

#[test]
fn each_handle_is_picked_where_it_is_drawn() {
    assert_eq!(pick(0.005, -0.005), Some(GizmoHandle::Move));
    // boxes inside the ring, arrows outside it, on the same axes for an unturned bone
    assert_eq!(pick(R * 0.62, 0.), Some(GizmoHandle::ScaleX));
    assert_eq!(pick(0., R * 0.62), Some(GizmoHandle::ScaleY));
    assert_eq!(pick(R * 1.3, 0.004), Some(GizmoHandle::MoveX));
    assert_eq!(pick(-0.004, R * 1.3), Some(GizmoHandle::MoveY));
    // the ring, anywhere around
    assert_eq!(pick(-R, 0.), Some(GizmoHandle::Rotate));
    assert_eq!(pick(R * 0.7071, -R * 0.7071), Some(GizmoHandle::Rotate));
}

#[test]
fn only_the_handles_take_the_cursor() {
    // between the point and the ring, between the arrows, and well outside
    assert_eq!(pick(-0.04, -0.02), None);
    assert_eq!(pick(R * 1.2, R * 1.2), None);
    assert_eq!(pick(0.3, 0.), None);
    assert_eq!(pick(-R * 1.3, 0.), None);
}

#[test]
fn scale_boxes_follow_the_bone_and_arrows_the_canvas() {
    let quarter = std::f32::consts::FRAC_PI_2;
    let turned = |x: f32, y: f32| gizmo_pick(Vec2::new(x, y), R, quarter, Vec2::new(1., 1.));
    // the bone's +x points up the canvas now
    assert_eq!(turned(0., R * 0.62), Some(GizmoHandle::ScaleX));
    assert_eq!(turned(-R * 0.62, 0.), Some(GizmoHandle::ScaleY));
    assert_eq!(turned(R * 1.3, 0.), Some(GizmoHandle::MoveX));
    // a flipped bone's box is on the side its art is
    let flipped = gizmo_pick(Vec2::new(-R * 0.62, 0.), R, 0., Vec2::new(-1., 1.));
    assert_eq!(flipped, Some(GizmoHandle::ScaleX));
}

fn run(s: &mut Shared) {
    while !s.events.events.is_empty() {
        #[rustfmt::skip]
        editor::iterate_events(
            &s.input, &mut s.config, &mut s.events, &mut s.camera, &mut s.edit_mode, &mut s.selections,
            &mut s.undo_states, &mut s.armature, &mut s.psd_armature, &mut s.copy_buffer, &mut s.ui, &mut s.renderer,
        );
    }
}

/// One bone, dragged from the canvas centre by (`dx`, `dy`) pixels with `handle`.
fn drag(rot: f32, mode: EditModes, handle: Option<GizmoHandle>, dx: f32, dy: f32) -> Bone {
    let mut s = Shared::default();
    let bone = Bone { id: 0, parent_id: -1, rot, scale: Vec2::new(1., 1.), pivot_scale: Vec2::new(1., 1.), ..Default::default() };
    s.armature.bones = vec![bone.clone()];
    s.selections.bone_idx = 0;
    s.selections.bone_ids = vec![0];
    s.selections.anim = usize::MAX;
    s.selections.anim_frame = -1;
    s.camera.window = Vec2::new(800., 600.);
    s.camera.zoom = 1000.;
    s.input.mouse_prev = Vec2::new(400., 300.);
    s.input.mouse = Vec2::new(400. + dx, 300. + dy);
    #[rustfmt::skip]
    edit_bone(
        &mut s.events, &s.edit_mode, mode, handle, &s.selections, &s.camera,
        &s.config, &s.input, &s.renderer, &bone, &vec![bone.clone()], &s.armature,
    );
    run(&mut s);
    s.armature.bones[0].clone()
}

#[test]
fn an_arrow_moves_along_its_axis_only() {
    // 30 px right and 30 px up the canvas, which is 0.1 of its half-height
    let free = drag(0., EditModes::Move, Some(GizmoHandle::Move), 30., -30.);
    assert!((free.pos.x - 100.).abs() < 0.01 && (free.pos.y - 100.).abs() < 0.01, "{:?}", free.pos);
    let x = drag(0., EditModes::Move, Some(GizmoHandle::MoveX), 30., -30.);
    assert!((x.pos.x - 100.).abs() < 0.01 && x.pos.y == 0., "{:?}", x.pos);
    let y = drag(0., EditModes::Move, Some(GizmoHandle::MoveY), 30., -30.);
    assert!(y.pos.x == 0. && (y.pos.y - 100.).abs() < 0.01, "{:?}", y.pos);
    // and never scales
    assert_eq!(x.scale, Vec2::new(1., 1.));
}

#[test]
fn a_box_scales_its_axis_of_the_bone_only() {
    let x = drag(0., EditModes::Scale, Some(GizmoHandle::ScaleX), 30., -30.);
    assert!((x.scale.x - 1.1).abs() < 1e-4 && x.scale.y == 1., "{:?}", x.scale);
    assert_eq!(x.pos, Vec2::new(0., 0.));

    // a bone turned a quarter: its x axis is up the canvas, so sideways does nothing
    let quarter = std::f32::consts::FRAC_PI_2;
    let up = drag(quarter, EditModes::Scale, Some(GizmoHandle::ScaleX), 0., -30.);
    assert!((up.scale.x - 1.1).abs() < 1e-4 && up.scale.y == 1., "{:?}", up.scale);
    let sideways = drag(quarter, EditModes::Scale, Some(GizmoHandle::ScaleX), 30., 0.);
    assert!((sideways.scale.x - 1.).abs() < 1e-4, "{:?}", sideways.scale);
}
