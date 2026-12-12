//! The Extrude tool: a new bone starts at the selected bone's tail (its origin, without
//! a length), as its child, and becomes the selection. Also the crash it used to hit:
//! the autosave's screenshot ran with the pose a bone short.

use keyternity_lib::editor;
use keyternity_lib::renderer::{construction, runtime_construction, tail_pos};
use keyternity_lib::shared::*;

fn run(s: &mut Shared) {
    while !s.events.events.is_empty() {
        #[rustfmt::skip]
        editor::iterate_events(
            &s.input, &mut s.config, &mut s.events, &mut s.camera, &mut s.edit_mode, &mut s.selections,
            &mut s.undo_states, &mut s.armature, &mut s.psd_armature, &mut s.copy_buffer, &mut s.ui, &mut s.renderer,
        );
    }
}

fn bone(id: i32, parent_id: i32, name: &str) -> Bone {
    Bone { id, parent_id, name: name.into(), scale: Vec2::new(1., 1.), ..Default::default() }
}

fn select(s: &mut Shared, idx: usize) {
    s.selections.bone_idx = idx;
    s.selections.bone_ids = vec![s.armature.bones[idx].id];
}

fn world(bones: &Vec<Bone>) -> Vec<Bone> {
    let mut w = bones.clone();
    construction(&mut w, bones);
    w
}

#[test]
fn the_new_bone_is_a_child_on_the_selected_bones_tail() {
    let mut s = Shared::default();
    let mut arm = bone(0, -1, "Arm");
    arm.pos = Vec2::new(10., 20.);
    arm.rot = 0.6;
    arm.length = 40.;
    s.armature.bones = vec![arm, bone(1, 0, "Art"), bone(2, -1, "Leg")];
    select(&mut s, 0);
    s.events.extrude_bone(Vec2::new(500., 500.));
    run(&mut s);

    // after Arm's children, before the next root
    let names: Vec<&str> = s.armature.bones.iter().map(|b| b.name.as_str()).collect();
    assert_eq!(names, ["Arm", "Art", "Arm 2", "Leg"]);
    let new = &s.armature.bones[2];
    assert_eq!(new.parent_id, 0);
    assert_eq!(s.selections.bone_idx, 2);
    assert_eq!(s.selections.bone_ids, vec![new.id]);
    assert_eq!(s.renderer.extrude_drag, Some(new.id));

    let w = world(&s.armature.bones);
    assert!((w[2].pos - tail_pos(&w[0])).mag() < 1e-3);
}

#[test]
fn a_point_bone_extrudes_from_its_origin_and_chains_continue() {
    let mut s = Shared::default();
    let mut hip = bone(0, -1, "Hip");
    hip.pos = Vec2::new(-5., 8.);
    s.armature.bones = vec![hip];
    select(&mut s, 0);
    s.events.extrude_bone(Vec2::ZERO);
    run(&mut s);
    let w = world(&s.armature.bones);
    assert!((w[1].pos - w[0].pos).mag() < 1e-3);

    // the drag gave it a length; the next one starts at its tail
    s.armature.bones[1].length = 30.;
    s.events.extrude_bone(Vec2::ZERO);
    run(&mut s);
    let names: Vec<&str> = s.armature.bones.iter().map(|b| b.name.as_str()).collect();
    assert_eq!(names, ["Hip", "Hip 2", "Hip 3"]);
    assert_eq!(s.armature.bones[2].parent_id, s.armature.bones[1].id);
    let w = world(&s.armature.bones);
    assert!((w[2].pos - tail_pos(&w[1])).mag() < 1e-3);
}

#[test]
fn with_nothing_selected_a_root_starts_under_the_cursor() {
    let mut s = Shared::default();
    s.armature.bones = vec![bone(0, -1, "Bone")];
    s.selections.bone_idx = usize::MAX;
    s.events.extrude_bone(Vec2::new(12., -34.));
    run(&mut s);
    let new = &s.armature.bones[1];
    assert_eq!((new.parent_id, new.name.as_str()), (-1, "Bone 2"));
    assert_eq!(new.pos, Vec2::new(12., -34.));
    assert_eq!(s.selections.bone_idx, 1);
}

#[test]
fn undo_removes_the_extruded_bone() {
    let mut s = Shared::default();
    s.armature.bones = vec![bone(0, -1, "Arm")];
    select(&mut s, 0);
    s.events.extrude_bone(Vec2::ZERO);
    run(&mut s);
    assert_eq!(s.armature.bones.len(), 2);
    s.events.undo();
    run(&mut s);
    assert_eq!(s.armature.bones.len(), 1);
}

#[test]
fn physics_survives_a_pose_that_is_a_bone_short() {
    // a bone was just added: the armature has it, last frame's animated pose doesn't
    let mut sway = bone(1, 0, "sway");
    sway.phys_sway = 1.;
    let animated = vec![bone(0, -1, "root"), sway.clone()];
    let armature_bones = vec![bone(0, -1, "root"), sway, bone(2, 1, "new")];
    let mut constructed = vec![];
    let out = runtime_construction(&mut constructed, &animated, armature_bones);
    assert_eq!(out.len(), 3);
    assert_eq!(constructed.len(), 2);
}

#[test]
fn physics_survives_a_pose_that_is_a_bone_long() {
    // a bone was just deleted: last frame's animated pose still has it
    let mut damped = bone(2, 0, "damped");
    damped.phys_rot_damping = 2.;
    let animated = vec![bone(0, -1, "root"), bone(1, 0, "kept"), damped];
    let armature_bones = vec![bone(0, -1, "root"), bone(1, 0, "kept")];
    let mut constructed = vec![];
    let out = runtime_construction(&mut constructed, &animated, armature_bones);
    assert_eq!(out.len(), 2);
}
