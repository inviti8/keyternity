//! glTF 2.0 exporter: one binary `.glb` with the rig, its textures and its animations.
//!
//! The export is baked: every animation is sampled on each of its frames, posed exactly as
//! the app poses it (`renderer::construction`: layers, inverse kinematics, face rigs), and
//! written as one key per frame. Nothing is translated feature by feature, so what plays
//! in a glTF viewer is what the app shows on that frame.
//!
//! How the rig maps onto glTF:
//! - **Part**: one per textured bone (and per texture it's swapped to). A part has a root
//!   node carrying the two things that change in steps: its depth (draw order, as a Z
//!   translation) and its visibility (scale 0 while hidden, or while another of the bone's
//!   textures shows).
//! - **Joints**: the app places a vertex by blending the transforms of the mesh's own bone
//!   and of the bones it's bound to. Each of those is a node under the part's root, keyed
//!   with its world transform. A skinned mesh's own node sits at the scene's root, as glTF
//!   asks. Joints are per part, not a shared hierarchy: a bone's pivot
//!   belongs to the mesh it moves, and world transforms can't shear, so a flat list is both
//!   exact and simple. A part that only follows its own bone is a plain node with a mesh.
//! - **Shapes** are morph targets, with their weights keyed.
//!
//! Inside the file everything is in the app's pixels (Y up, as in glTF); the top node scales
//! it to scene units.

use crate::renderer::{construction, create_tex_rect, get_path_normal_angle};
use crate::shared::*;
use crate::utils;
use serde_json::{json, Value};
use std::collections::HashMap;

#[derive(Clone, PartialEq, Debug)]
pub struct GltfOptions {
    /// scene units per pixel
    pub scale: f32,
    /// distance in scene units between one part and the next in draw order
    pub layer_gap: f32,
    /// alpha-test materials (hard edges, order-independent) instead of alpha blending
    pub cutout: bool,
}

impl Default for GltfOptions {
    fn default() -> Self {
        GltfOptions { scale: 0.01, layer_gap: 0.001, cutout: false }
    }
}

pub struct GltfFile {
    pub glb: Vec<u8>,
    /// what was left out or changed, for the user
    pub notes: Vec<String>,
}

/// What moves a vertex.
#[derive(Clone, PartialEq, Debug)]
enum Joint {
    /// a bone: the mesh's own, or one it's bound to
    Bone(i32),
    /// a path bind (by index) at a vertex weight: the vertex sits at the bind bone, turned
    /// to the path's normal and scaled by its weight
    Path(usize, f32),
}

/// One bone's state on one frame.
#[derive(Clone, Default)]
struct BoneState {
    pos: Vec2,
    rot: f32,
    scale: Vec2,
    /// itself or a parent
    hidden: bool,
    tex: String,
    /// place in the draw order
    rank: usize,
    pivot_pos: Vec2,
    pivot_rot: f32,
    pivot_scale: Vec2,
    shape_w: Vec<f32>,
    /// per bind: the path's normal angle (unused for weight binds)
    path_rot: Vec<f32>,
}

type Pose = Vec<BoneState>;

struct Part {
    bone: usize,
    name: String,
    tex: Texture,
    /// the mesh, in its own space: the bone's, or for a plain sprite the texture's quad
    verts: Vec<Vertex>,
    indices: Vec<u32>,
    joints: Vec<Joint>,
    /// per vertex: up to 4 (joint, weight), summing to 1
    infl: Vec<Vec<(usize, f32)>>,
    /// follows its own bone only: a node with a mesh, no skin
    plain: bool,
}

#[derive(Clone, Copy, PartialEq)]
struct Trs {
    pos: Vec2,
    rot: f32,
    scale: Vec2,
}

/// The world pose of a local (animated) pose, as the app constructs it.
fn sample(local: Vec<Bone>) -> Pose {
    let mut world = local.clone();
    construction(&mut world, &local);

    // the app draws bones in z-index order, ties in list order
    let mut order: Vec<usize> = (0..local.len()).collect();
    order.sort_by_key(|&i| local[i].zindex);
    let mut rank = vec![0; local.len()];
    for (r, &i) in order.iter().enumerate() {
        rank[i] = r;
    }

    let index: HashMap<i32, usize> = local.iter().enumerate().map(|(i, b)| (b.id, i)).collect();
    let hidden = |mut i: usize| loop {
        if local[i].hidden {
            return true;
        }
        match index.get(&local[i].parent_id) {
            Some(&p) if p != i => i = p,
            _ => return false,
        }
    };

    (0..local.len())
        .map(|i| {
            let w = &world[i];
            let path_rot = (0..w.binds.len())
                .map(|bi| if path_bind(w, bi, &index) { get_path_normal_angle(&world, w, bi) } else { 0. })
                .collect();
            BoneState {
                pos: w.pos,
                rot: w.rot,
                scale: w.scale,
                hidden: hidden(i),
                tex: local[i].tex.clone(),
                rank: rank[i],
                pivot_pos: w.pivot_pos,
                pivot_rot: w.pivot_rot,
                pivot_scale: w.pivot_scale,
                shape_w: w.shapes.iter().map(|s| s.weight).collect(),
                path_rot,
            }
        })
        .collect()
}

/// Bind `bi` moves its vertices along a path (`renderer::construct_verts`).
fn path_bind(bone: &Bone, bi: usize, index: &HashMap<i32, usize>) -> bool {
    let binds = &bone.binds;
    let prev = bi.saturating_sub(1);
    let next = (bi + 1).min(binds.len() - 1);
    binds[bi].is_path && [prev, bi, next].iter().all(|&i| index.contains_key(&binds[i].bone_id))
}

/// Which joints move each vertex of a mesh and by how much, following
/// `renderer::construct_verts`: binds apply in order, each pulling the vertex toward its
/// bone by its weight, and a path bind replaces whatever came before it.
fn influences(bone: &Bone, verts: &[Vertex], index: &HashMap<i32, usize>) -> (Vec<Joint>, Vec<Vec<(usize, f32)>>, usize) {
    let mut joints: Vec<Joint> = vec![];
    let mut all = vec![];
    let mut cut = 0;
    for vert in verts {
        let mut list: Vec<(Joint, f32)> = vec![(Joint::Bone(bone.id), 1.)];
        for (bi, bind) in bone.binds.iter().enumerate() {
            if !index.contains_key(&bind.bone_id) {
                continue;
            }
            for bv in bind.verts.iter().filter(|bv| bv.id as u32 == vert.id) {
                if !bind.is_path {
                    for l in &mut list {
                        l.1 *= 1. - bv.weight;
                    }
                    let joint = Joint::Bone(bind.bone_id);
                    match list.iter_mut().find(|l| l.0 == joint) {
                        Some(l) => l.1 += bv.weight,
                        None => list.push((joint, bv.weight)),
                    }
                } else if path_bind(bone, bi, index) {
                    list = vec![(Joint::Path(bi, bv.weight), 1.)];
                }
            }
        }

        // glTF skins a vertex by at most 4 joints
        list.retain(|l| l.1.abs() > 1e-5);
        list.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        if list.len() > 4 {
            list.truncate(4);
            cut += 1;
        }
        let sum: f32 = list.iter().map(|l| l.1).sum();
        if list.is_empty() || sum.abs() < 1e-5 {
            list = vec![(Joint::Bone(bone.id), 1.)];
        } else {
            list.iter_mut().for_each(|l| l.1 /= sum);
        }

        let entry = list
            .into_iter()
            .map(|(joint, w)| {
                let j = joints.iter().position(|j| *j == joint).unwrap_or_else(|| {
                    joints.push(joint);
                    joints.len() - 1
                });
                (j, w)
            })
            .collect();
        all.push(entry);
    }
    (joints, all, cut)
}

impl Part {
    /// A joint's transform on a frame: where `construct_verts` and the renderer's pivot
    /// offset put a vertex that follows it.
    fn joint(&self, j: usize, arm: &Armature, index: &HashMap<i32, usize>, pose: &Pose) -> Trs {
        let own = &pose[self.bone];
        let pivot = utils::rotate(&(self.tex.size * own.pivot_pos), own.rot);
        match &self.joints[j] {
            Joint::Bone(id) => {
                let b = &pose[index[id]];
                Trs { pos: b.pos + pivot, rot: b.rot + own.pivot_rot, scale: b.scale * own.pivot_scale }
            }
            Joint::Path(bi, weight) => {
                let b = &pose[index[&arm.bones[self.bone].binds[*bi].bone_id]];
                Trs { pos: b.pos + pivot, rot: own.path_rot[*bi], scale: Vec2::new(*weight, *weight) }
            }
        }
    }

    fn visible(&self, pose: &Pose) -> bool {
        !pose[self.bone].hidden && pose[self.bone].tex == self.tex.name
    }
}

/// The texture a bone shows by name, as `Armature::tex_of` finds it.
fn tex_named<'a>(arm: &'a Armature, name: &str) -> Option<&'a Texture> {
    if name.is_empty() {
        return None;
    }
    arm.styles.iter().filter(|s| s.active).find_map(|s| s.textures.iter().find(|t| t.name == name))
}

/// The file's binary chunk, with the buffer views and accessors into it.
#[derive(Default)]
struct Bin {
    data: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
}

impl Bin {
    fn view(&mut self, bytes: &[u8], target: Option<u32>) -> usize {
        while self.data.len() % 4 != 0 {
            self.data.push(0);
        }
        let mut view = json!({ "buffer": 0, "byteOffset": self.data.len(), "byteLength": bytes.len() });
        if let Some(target) = target {
            view["target"] = json!(target);
        }
        self.data.extend_from_slice(bytes);
        self.views.push(view);
        self.views.len() - 1
    }

    /// An accessor of floats: `width` per element. `bounds` adds min and max, which glTF
    /// requires of positions and animation times.
    fn floats(&mut self, values: &[f32], width: usize, target: Option<u32>, bounds: bool) -> usize {
        let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        let view = self.view(&bytes, target);
        let ty = ["SCALAR", "VEC2", "VEC3", "VEC4"][width - 1];
        let mut acc = json!({ "bufferView": view, "componentType": 5126, "count": values.len() / width, "type": ty });
        if bounds {
            let fold = |f: fn(f32, f32) -> f32, start: f32| -> Vec<f32> {
                (0..width).map(|c| values.iter().skip(c).step_by(width).fold(start, |a, v| f(a, *v))).collect()
            };
            acc["min"] = json!(fold(f32::min, f32::MAX));
            acc["max"] = json!(fold(f32::max, f32::MIN));
        }
        self.accessors.push(acc);
        self.accessors.len() - 1
    }

    fn indices(&mut self, values: &[u32]) -> usize {
        let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        let view = self.view(&bytes, Some(34963));
        self.accessors.push(json!({ "bufferView": view, "componentType": 5125, "count": values.len(), "type": "SCALAR" }));
        self.accessors.len() - 1
    }

    fn joints(&mut self, values: &[u16]) -> usize {
        let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        let view = self.view(&bytes, Some(34962));
        self.accessors.push(json!({ "bufferView": view, "componentType": 5123, "count": values.len() / 4, "type": "VEC4" }));
        self.accessors.len() - 1
    }
}

fn quat(rot: f32) -> [f32; 4] {
    [0., 0., (rot / 2.).sin(), (rot / 2.).cos()]
}

fn node_trs(node: &mut Value, trs: &Trs, z: f32) {
    node["translation"] = json!([trs.pos.x, trs.pos.y, z]);
    node["rotation"] = json!(quat(trs.rot));
    node["scale"] = json!([trs.scale.x, trs.scale.y, 1.]);
}

/// One animation being written.
struct Clip<'a> {
    bin: &'a mut Bin,
    times: usize,
    samplers: Vec<Value>,
    channels: Vec<Value>,
}

impl Clip<'_> {
    /// A channel of one key per frame, unless every key is the node's rest value.
    fn channel(&mut self, node: usize, path: &str, width: usize, keys: Vec<f32>, rest: &[f32], step: bool) {
        if keys.chunks(rest.len()).all(|k| k.iter().zip(rest).all(|(a, b)| (a - b).abs() < 1e-6)) {
            return;
        }
        let output = self.bin.floats(&keys, width, None, false);
        let interpolation = if step { "STEP" } else { "LINEAR" };
        self.samplers.push(json!({ "input": self.times, "output": output, "interpolation": interpolation }));
        self.channels.push(json!({ "sampler": self.samplers.len() - 1, "target": { "node": node, "path": path } }));
    }
}

pub fn export(armature: &Armature, name: &str, opts: &GltfOptions) -> Result<GltfFile, String> {
    if armature.bones.is_empty() {
        return Err("Armature has no bones".to_string());
    }
    if opts.scale <= 0. {
        return Err("The scale must be above 0".to_string());
    }

    // only keys the app plays: dead (-1) ones dropped, sorted by frame
    let mut arm = armature.clone();
    // layers that follow the playback clock start from the animation's own frame
    arm.clock = None;
    for anim in &mut arm.animations {
        anim.keyframes.retain(|kf| kf.frame >= 0);
        anim.sort_keyframes();
    }
    let index: HashMap<i32, usize> = arm.bones.iter().enumerate().map(|(i, b)| (b.id, i)).collect();

    // pose everything first: the textures a bone is swapped to decide its parts
    let rest = sample(arm.bones.clone());
    let mut clips: Vec<(usize, Vec<Pose>)> = vec![];
    for a in 0..arm.animations.len() {
        let anim = &arm.animations[a];
        if anim.keyframes.is_empty() && anim.layers.is_empty() {
            continue;
        }
        let poses = (0..=anim.last_frame()).map(|f| sample(arm.animate(a, f, None))).collect();
        clips.push((a, poses));
    }

    let mut notes: Vec<String> = vec![];
    let mut parts: Vec<Part> = vec![];
    let mut cut = 0;
    let mut missing: Vec<String> = vec![];
    for (b, bone) in arm.bones.iter().enumerate() {
        let mut names: Vec<&String> = vec![&rest[b].tex];
        for (_, poses) in &clips {
            for pose in poses {
                if !names.contains(&&pose[b].tex) {
                    names.push(&pose[b].tex);
                }
            }
        }
        names.retain(|n| !n.is_empty());
        let mut made = 0;
        let mut bone_cut = 0;
        for tex_name in &names {
            let Some(tex) = tex_named(&arm, tex_name) else {
                if !missing.contains(tex_name) {
                    missing.push((*tex_name).clone());
                }
                continue;
            };
            // a bone without a mesh of its own is drawn as its texture's quad
            let (verts, indices) = if bone.verts_edited && !bone.vertices.is_empty() {
                (bone.vertices.clone(), bone.indices.clone())
            } else {
                create_tex_rect(&tex.size)
            };
            let (joints, infl, cut) = influences(bone, &verts, &index);
            bone_cut = cut;
            let plain = joints.len() == 1 && joints[0] == Joint::Bone(bone.id);
            let name = if names.len() > 1 { format!("{} [{}]", bone.name, tex.name) } else { bone.name.clone() };
            parts.push(Part { bone: b, name, tex: tex.clone(), verts, indices, joints, infl, plain });
            made += 1;
        }
        if made > 0 {
            cut += bone_cut;
        }
    }
    if parts.is_empty() {
        return Err("Nothing to export: no bone shows a texture of an active style".to_string());
    }

    let mut bin = Bin::default();

    // textures: one image each, embedded
    let mut images: Vec<Value> = vec![];
    let mut tex_index: HashMap<String, usize> = HashMap::new();
    for part in &parts {
        if tex_index.contains_key(&part.tex.name) {
            continue;
        }
        let data = arm.tex_data(&part.tex).ok_or(format!("Texture '{}' has no image", part.tex.name))?;
        let mut png = vec![];
        data.image
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .map_err(|e| format!("Texture '{}': {}", part.tex.name, e))?;
        let view = bin.view(&png, None);
        tex_index.insert(part.tex.name.clone(), images.len());
        images.push(json!({ "name": part.tex.name, "bufferView": view, "mimeType": "image/png" }));
    }
    let textures: Vec<Value> = (0..images.len()).map(|i| json!({ "sampler": 0, "source": i })).collect();

    let gap = opts.layer_gap / opts.scale;
    let depth = |pose: &Pose, part: &Part| pose[part.bone].rank as f32 * gap;

    let mut nodes: Vec<Value> = vec![];
    let mut meshes: Vec<Value> = vec![];
    let mut materials: Vec<Value> = vec![];
    let mut skins: Vec<Value> = vec![];
    // per part: its root node, its joints' nodes, and the node with the mesh
    let mut part_nodes: Vec<(usize, Vec<usize>, usize)> = vec![];
    let mut scene_nodes: Vec<usize> = vec![];

    for part in &parts {
        let bone = &arm.bones[part.bone];

        // geometry, in the mesh's own space
        let pos: Vec<f32> = part.verts.iter().flat_map(|v| [v.pos.x, v.pos.y, 0.]).collect();
        let uv: Vec<f32> = part.verts.iter().flat_map(|v| [v.uv.x, v.uv.y]).collect();
        let mut attributes = json!({
            "POSITION": bin.floats(&pos, 3, Some(34962), true),
            "TEXCOORD_0": bin.floats(&uv, 2, Some(34962), false),
        });
        if !part.plain {
            let mut joints = vec![];
            let mut weights = vec![];
            for entry in &part.infl {
                for k in 0..4 {
                    let (j, w) = entry.get(k).copied().unwrap_or((0, 0.));
                    joints.push(j as u16);
                    weights.push(w);
                }
            }
            attributes["JOINTS_0"] = json!(bin.joints(&joints));
            attributes["WEIGHTS_0"] = json!(bin.floats(&weights, 4, Some(34962), false));
        }

        let t = bone.tint;
        let mut material = json!({
            "name": part.tex.name,
            "pbrMetallicRoughness": {
                "baseColorTexture": { "index": tex_index[&part.tex.name] },
                "baseColorFactor": [t.r, t.g, t.b, t.a],
                "metallicFactor": 0.,
                "roughnessFactor": 1.,
            },
            // art isn't lit; viewers without the extension fall back to a matte surface
            "extensions": { "KHR_materials_unlit": {} },
            "doubleSided": true,
            "alphaMode": if opts.cutout { "MASK" } else { "BLEND" },
        });
        if opts.cutout {
            material["alphaCutoff"] = json!(0.5);
        }
        materials.push(material);

        let mut primitive = json!({
            "attributes": attributes,
            "indices": bin.indices(&part.indices),
            "material": materials.len() - 1,
        });
        let mut mesh = json!({ "name": part.name });
        let shaped = bone.verts_edited && !bone.shapes.is_empty();
        if shaped {
            let slot: HashMap<u32, usize> = part.verts.iter().enumerate().map(|(i, v)| (v.id, i)).collect();
            let mut targets = vec![];
            for shape in &bone.shapes {
                let mut deltas = vec![0.; part.verts.len() * 3];
                for d in &shape.deltas {
                    if let Some(&i) = slot.get(&d.vert) {
                        deltas[i * 3] += d.delta.x;
                        deltas[i * 3 + 1] += d.delta.y;
                    }
                }
                targets.push(json!({ "POSITION": bin.floats(&deltas, 3, Some(34962), true) }));
            }
            primitive["targets"] = json!(targets);
            mesh["weights"] = json!(rest[part.bone].shape_w);
            mesh["extras"] = json!({ "targetNames": bone.shapes.iter().map(|s| &s.name).collect::<Vec<_>>() });
        }
        mesh["primitives"] = json!([primitive]);
        meshes.push(mesh);
        let mesh = meshes.len() - 1;

        // nodes
        let root = nodes.len();
        let shown = if part.visible(&rest) { 1. } else { 0. };
        nodes.push(json!({
            "name": part.name,
            "translation": [0., 0., depth(&rest, part)],
            "scale": [shown, shown, shown],
            // which bone and texture this part is, for tools reading the file
            "extras": { "bone": bone.id, "texture": part.tex.name },
        }));
        let mut joint_nodes = vec![];
        for j in 0..part.joints.len() {
            let label = match &part.joints[j] {
                Joint::Bone(id) if *id == bone.id => format!("{} (joint)", part.name),
                Joint::Bone(id) => format!("{} > {}", part.name, arm.bones[index[id]].name),
                Joint::Path(bi, _) => format!("{} > {} (path)", part.name, arm.bones[index[&bone.binds[*bi].bone_id]].name),
            };
            let mut node = json!({ "name": label });
            node_trs(&mut node, &part.joint(j, &arm, &index, &rest), 0.);
            joint_nodes.push(nodes.len());
            nodes.push(node);
        }
        let mesh_node = if part.plain {
            nodes[joint_nodes[0]]["name"] = json!(format!("{} (mesh)", part.name));
            nodes[joint_nodes[0]]["mesh"] = json!(mesh);
            joint_nodes[0]
        } else {
            skins.push(json!({ "name": part.name, "joints": joint_nodes }));
            nodes.push(json!({ "name": format!("{} (mesh)", part.name), "mesh": mesh, "skin": skins.len() - 1 }));
            nodes.len() - 1
        };
        // a skinned mesh follows its joints alone, so glTF wants its node at the scene's root
        if !part.plain {
            scene_nodes.push(mesh_node);
        }
        nodes[root]["children"] = json!(joint_nodes);
        part_nodes.push((root, joint_nodes, mesh_node));
    }

    scene_nodes.insert(0, nodes.len());
    nodes.push(json!({
        "name": name,
        "scale": [opts.scale, opts.scale, opts.scale],
        "children": part_nodes.iter().map(|p| p.0).collect::<Vec<_>>(),
    }));

    // animations: one key per frame
    let mut animations: Vec<Value> = vec![];
    for (a, poses) in &clips {
        let anim = &arm.animations[*a];
        let fps = if anim.fps > 0 { anim.fps as f32 } else { 60. };
        let times: Vec<f32> = (0..poses.len()).map(|f| f as f32 / fps).collect();
        let times = bin.floats(&times, 1, None, true);
        let mut clip = Clip { bin: &mut bin, times, samplers: vec![], channels: vec![] };

        for (p, part) in parts.iter().enumerate() {
            let (root, joint_nodes, mesh_node) = &part_nodes[p];

            // draw order and visibility change between frames, never during one
            let z: Vec<f32> = poses.iter().flat_map(|pose| [0., 0., depth(pose, part)]).collect();
            clip.channel(*root, "translation", 3, z, &[0., 0., depth(&rest, part)], true);
            let shown = |pose: &Pose| if part.visible(pose) { 1. } else { 0. };
            let vis: Vec<f32> = poses.iter().flat_map(|pose| [shown(pose); 3]).collect();
            clip.channel(*root, "scale", 3, vis, &[shown(&rest); 3], true);

            for (j, node) in joint_nodes.iter().enumerate() {
                let at_rest = part.joint(j, &arm, &index, &rest);
                let keys: Vec<Trs> = poses.iter().map(|pose| part.joint(j, &arm, &index, pose)).collect();
                let t: Vec<f32> = keys.iter().flat_map(|k| [k.pos.x, k.pos.y, 0.]).collect();
                clip.channel(*node, "translation", 3, t, &[at_rest.pos.x, at_rest.pos.y, 0.], false);
                // neighbouring keys on the same side of the quaternion sphere, so every
                // player takes the short way round
                let mut last = quat(at_rest.rot);
                let mut r = vec![];
                for k in &keys {
                    let mut q = quat(k.rot);
                    if q[2] * last[2] + q[3] * last[3] < 0. {
                        q = [0., 0., -q[2], -q[3]];
                    }
                    r.extend(q);
                    last = q;
                }
                let turned = keys.iter().any(|k| (k.rot - at_rest.rot).abs() > 1e-6);
                // (an impossible rest value keeps the channel when the joint turns at all)
                let rest_q = if turned { [9.; 4] } else { quat(at_rest.rot) };
                clip.channel(*node, "rotation", 4, r, &rest_q, false);
                let s: Vec<f32> = keys.iter().flat_map(|k| [k.scale.x, k.scale.y, 1.]).collect();
                clip.channel(*node, "scale", 3, s, &[at_rest.scale.x, at_rest.scale.y, 1.], false);
            }

            let bone = &arm.bones[part.bone];
            if bone.verts_edited && !bone.shapes.is_empty() {
                let w: Vec<f32> = poses.iter().flat_map(|pose| pose[part.bone].shape_w.clone()).collect();
                clip.channel(*mesh_node, "weights", 1, w, &rest[part.bone].shape_w, false);
            }
        }

        if !clip.channels.is_empty() {
            animations.push(json!({ "name": anim.name, "samplers": clip.samplers, "channels": clip.channels }));
        }
    }

    // what didn't make it
    if cut > 0 {
        notes.push(format!("{cut} vertices follow more than 4 bones; glTF allows 4, so their smallest weights were dropped."));
    }
    for name in &missing {
        notes.push(format!("Texture '{name}' isn't in an active style, so the bones showing it were left out."));
    }
    let physics = arm.bones.iter().any(|b| b.phys_pos_damping > 0. || b.phys_rot_damping > 0. || b.phys_scale_damping > 0.);
    if physics {
        notes.push("Physics isn't exported: bones with physics follow their keys only.".to_string());
    }
    let tint_keys = arm.animations.iter().any(|a| {
        let layers = a.layers.iter().flat_map(|l| l.keyframes.iter());
        a.keyframes.iter().chain(layers).any(|kf| {
            matches!(kf.element, AnimElement::TintR | AnimElement::TintG | AnimElement::TintB | AnimElement::TintA)
        })
    });
    if tint_keys {
        notes.push("Tint keys aren't exported: parts keep their setup tint.".to_string());
    }
    if arm.animations.iter().any(|a| !a.clips.is_empty()) {
        notes.push("Audio clips aren't exported.".to_string());
    }

    while bin.data.len() % 4 != 0 {
        bin.data.push(0);
    }
    let mut root = json!({
        "asset": { "version": "2.0", "generator": format!("Keyternity {}", env!("CARGO_PKG_VERSION")) },
        "extensionsUsed": ["KHR_materials_unlit"],
        "scene": 0,
        "scenes": [{ "name": name, "nodes": scene_nodes }],
        "nodes": nodes,
        "meshes": meshes,
        "materials": materials,
        "textures": textures,
        "images": images,
        "samplers": [{ "magFilter": 9729, "minFilter": 9987, "wrapS": 33071, "wrapT": 33071 }],
        "accessors": bin.accessors,
        "bufferViews": bin.views,
        "buffers": [{ "byteLength": bin.data.len() }],
    });
    if !skins.is_empty() {
        root["skins"] = json!(skins);
    }
    if !animations.is_empty() {
        root["animations"] = json!(animations);
    }

    Ok(GltfFile { glb: glb(&root, bin.data), notes })
}

/// The binary container: a header, the JSON chunk, then the binary chunk.
fn glb(root: &Value, bin: Vec<u8>) -> Vec<u8> {
    let mut text = serde_json::to_vec(root).unwrap();
    while text.len() % 4 != 0 {
        text.push(b' ');
    }
    let mut out = vec![];
    out.extend(b"glTF");
    out.extend(2u32.to_le_bytes());
    out.extend((12 + 8 + text.len() as u32 + 8 + bin.len() as u32).to_le_bytes());
    out.extend((text.len() as u32).to_le_bytes());
    out.extend(b"JSON");
    out.extend(text);
    out.extend((bin.len() as u32).to_le_bytes());
    out.extend(b"BIN\0");
    out.extend(bin);
    out
}
