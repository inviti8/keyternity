//! glTF exporter tests: the exported file is read back and played as a glTF viewer would
//! (node hierarchy, skinning, morph targets, one key per frame), and every vertex is
//! compared with where the app itself puts it on that frame.
//!
//! Set `GLTF_OUT_DIR` to also write the `.glb` files, to open in a viewer.

use keyternity_lib::gltf_export::{self, GltfOptions};
use keyternity_lib::renderer::{construction, create_tex_rect};
use keyternity_lib::shared::*;
use keyternity_lib::utils;
use serde_json::Value;
use std::collections::HashMap;

fn load_skf(path: &str) -> Armature {
    let mut shared = Shared::default();
    let ctx = egui::Context::default();
    let file = std::fs::File::open(path).unwrap();
    utils::import(file, &mut shared, None, None, None, Some(&ctx));
    shared.armature
}

/// A parsed `.glb`.
struct Glb {
    json: Value,
    bin: Vec<u8>,
}

impl Glb {
    fn parse(bytes: &[u8]) -> Glb {
        let u32_at = |i: usize| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap()) as usize;
        assert_eq!(&bytes[0..4], b"glTF");
        assert_eq!(u32_at(4), 2);
        assert_eq!(u32_at(8), bytes.len(), "the header's length is the file's");
        let json_len = u32_at(12);
        assert_eq!(&bytes[16..20], b"JSON");
        assert_eq!(json_len % 4, 0);
        let json: Value = serde_json::from_slice(&bytes[20..20 + json_len]).unwrap();
        let bin_at = 20 + json_len;
        let bin_len = u32_at(bin_at);
        assert_eq!(&bytes[bin_at + 4..bin_at + 8], b"BIN\0");
        let bin = bytes[bin_at + 8..bin_at + 8 + bin_len].to_vec();
        assert_eq!(bin_at + 8 + bin_len, bytes.len());
        assert_eq!(json["buffers"][0]["byteLength"].as_u64().unwrap() as usize, bin.len());
        Glb { json, bin }
    }

    fn bytes(&self, accessor: usize) -> (&[u8], usize, &Value) {
        let acc = &self.json["accessors"][accessor];
        let view = &self.json["bufferViews"][acc["bufferView"].as_u64().unwrap() as usize];
        let start = view["byteOffset"].as_u64().unwrap() as usize;
        let len = view["byteLength"].as_u64().unwrap() as usize;
        assert!(start % 4 == 0 && start + len <= self.bin.len());
        (&self.bin[start..start + len], acc["count"].as_u64().unwrap() as usize, acc)
    }

    fn floats(&self, accessor: usize) -> Vec<f32> {
        let (bytes, count, acc) = self.bytes(accessor);
        assert_eq!(acc["componentType"], 5126);
        let width = match acc["type"].as_str().unwrap() {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            other => panic!("{other}"),
        };
        assert_eq!(bytes.len(), count * width * 4);
        bytes.chunks(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect()
    }

    fn u16s(&self, accessor: usize) -> Vec<u16> {
        let (bytes, _, acc) = self.bytes(accessor);
        assert_eq!(acc["componentType"], 5123);
        bytes.chunks(2).map(|c| u16::from_le_bytes(c.try_into().unwrap())).collect()
    }

    fn u32s(&self, accessor: usize) -> Vec<u32> {
        let (bytes, _, acc) = self.bytes(accessor);
        assert_eq!(acc["componentType"], 5125);
        bytes.chunks(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect()
    }
}

/// A node transform in the plane: rotation about Z and scale, plus a 3D translation.
#[derive(Clone, Copy)]
struct Xf {
    m: [f32; 4],
    t: [f32; 3],
    /// Z scale, to tell a part scaled to nothing
    zs: f32,
}

impl Xf {
    fn then(&self, child: &Xf) -> Xf {
        let (a, b) = (self.m, child.m);
        let p = self.point(child.t[0], child.t[1]);
        Xf {
            m: [a[0] * b[0] + a[1] * b[2], a[0] * b[1] + a[1] * b[3], a[2] * b[0] + a[3] * b[2], a[2] * b[1] + a[3] * b[3]],
            t: [p.0, p.1, self.t[2] + self.zs * child.t[2]],
            zs: self.zs * child.zs,
        }
    }
    fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.m[0] * x + self.m[1] * y + self.t[0], self.m[2] * x + self.m[3] * y + self.t[1])
    }
}

/// The scene on one key of one animation (or at rest), as a viewer would pose it.
struct Player<'a> {
    glb: &'a Glb,
    parent: HashMap<usize, usize>,
    /// (node, path) → the key's values
    keyed: HashMap<(usize, String), Vec<f32>>,
}

impl<'a> Player<'a> {
    fn new(glb: &'a Glb, key: Option<(usize, usize)>) -> Player<'a> {
        let mut parent = HashMap::new();
        for (n, node) in glb.json["nodes"].as_array().unwrap().iter().enumerate() {
            for c in node["children"].as_array().into_iter().flatten() {
                parent.insert(c.as_u64().unwrap() as usize, n);
            }
        }
        let mut keyed = HashMap::new();
        if let Some((a, f)) = key {
            let anim = &glb.json["animations"][a];
            for ch in anim["channels"].as_array().unwrap() {
                let sampler = &anim["samplers"][ch["sampler"].as_u64().unwrap() as usize];
                let times = glb.floats(sampler["input"].as_u64().unwrap() as usize);
                let out = glb.floats(sampler["output"].as_u64().unwrap() as usize);
                let width = out.len() / times.len();
                let node = ch["target"]["node"].as_u64().unwrap() as usize;
                let path = ch["target"]["path"].as_str().unwrap().to_string();
                keyed.insert((node, path), out[f * width..(f + 1) * width].to_vec());
            }
        }
        Player { glb, parent, keyed }
    }

    fn value(&self, node: usize, path: &str, default: &[f32]) -> Vec<f32> {
        if let Some(v) = self.keyed.get(&(node, path.to_string())) {
            return v.clone();
        }
        match self.glb.json["nodes"][node][path].as_array() {
            Some(v) => v.iter().map(|x| x.as_f64().unwrap() as f32).collect(),
            None => default.to_vec(),
        }
    }

    fn local(&self, node: usize) -> Xf {
        let t = self.value(node, "translation", &[0., 0., 0.]);
        let q = self.value(node, "rotation", &[0., 0., 0., 1.]);
        let s = self.value(node, "scale", &[1., 1., 1.]);
        assert!(q[0] == 0. && q[1] == 0., "rotations are about Z");
        assert!(((q[2] * q[2] + q[3] * q[3]).sqrt() - 1.).abs() < 1e-4, "unit quaternion");
        let rot = 2. * q[2].atan2(q[3]);
        let (sin, cos) = rot.sin_cos();
        Xf { m: [cos * s[0], -sin * s[1], sin * s[0], cos * s[1]], t: [t[0], t[1], t[2]], zs: s[2] }
    }

    fn world(&self, node: usize) -> Xf {
        match self.parent.get(&node) {
            Some(&p) => self.world(p).then(&self.local(node)),
            None => self.local(node),
        }
    }

    /// A mesh node's vertices in the scene: morph targets, then skinning or the node.
    fn verts(&self, node: usize) -> Vec<(f32, f32)> {
        let n = &self.glb.json["nodes"][node];
        let mesh = &self.glb.json["meshes"][n["mesh"].as_u64().unwrap() as usize];
        let prim = &mesh["primitives"][0];
        let acc = |v: &Value| v.as_u64().unwrap() as usize;
        let mut pos = self.glb.floats(acc(&prim["attributes"]["POSITION"]));

        if let Some(targets) = prim["targets"].as_array() {
            let rest: Vec<f32> = mesh["weights"].as_array().unwrap().iter().map(|w| w.as_f64().unwrap() as f32).collect();
            let weights = self.keyed.get(&(node, "weights".to_string())).cloned().unwrap_or(rest);
            assert_eq!(weights.len(), targets.len());
            for (t, w) in targets.iter().zip(&weights) {
                let delta = self.glb.floats(acc(&t["POSITION"]));
                assert_eq!(delta.len(), pos.len());
                pos.iter_mut().zip(&delta).for_each(|(p, d)| *p += d * w);
            }
        }

        let Some(skin) = n["skin"].as_u64() else {
            let world = self.world(node);
            return pos.chunks(3).map(|p| world.point(p[0], p[1])).collect();
        };
        // the default inverse bind matrices are identities
        let skin = &self.glb.json["skins"][skin as usize];
        assert!(skin.get("inverseBindMatrices").is_none());
        let joints: Vec<Xf> = skin["joints"].as_array().unwrap().iter().map(|j| self.world(acc(j))).collect();
        let idx = self.glb.u16s(acc(&prim["attributes"]["JOINTS_0"]));
        let weights = self.glb.floats(acc(&prim["attributes"]["WEIGHTS_0"]));
        pos.chunks(3)
            .enumerate()
            .map(|(v, p)| {
                let w = &weights[v * 4..v * 4 + 4];
                assert!((w.iter().sum::<f32>() - 1.).abs() < 1e-4, "weights sum to 1");
                let mut out = (0., 0.);
                for k in 0..4 {
                    assert!(w[k] != 0. || idx[v * 4 + k] == 0, "unused joint slots are 0");
                    let q = joints[idx[v * 4 + k] as usize].point(p[0], p[1]);
                    out = (out.0 + q.0 * w[k], out.1 + q.1 * w[k]);
                }
                out
            })
            .collect()
    }
}

fn tex_named<'a>(arm: &'a Armature, name: &str) -> Option<&'a Texture> {
    arm.styles.iter().filter(|s| s.active).find_map(|s| s.textures.iter().find(|t| t.name == name))
}

/// Compare a played key with the app's pose of the same frame. Returns how many parts
/// were visible.
fn compare(arm: &Armature, glb: &Glb, key: Option<(usize, usize)>, mut local: Vec<Bone>, opts: &GltfOptions, exact: bool) -> usize {
    // as the app does each frame: a bone without a mesh of its own gets its texture's quad
    for bone in &mut local {
        if let Some(tex) = tex_named(arm, &bone.tex).filter(|_| !bone.verts_edited) {
            (bone.vertices, bone.indices) = create_tex_rect(&tex.size);
        }
    }
    let mut world = local.clone();
    construction(&mut world, &local);
    let player = Player::new(glb, key);
    let nodes = glb.json["nodes"].as_array().unwrap();
    let top = glb.json["scenes"][0]["nodes"][0].as_u64().unwrap() as usize;

    let hidden = |mut i: usize| loop {
        if local[i].hidden {
            return true;
        }
        match local.iter().position(|b| b.id == local[i].parent_id) {
            Some(p) => i = p,
            None => return false,
        }
    };

    // (depth, z-index, list position) of the parts that show
    let mut shown: Vec<(f32, i32, usize)> = vec![];
    for root in nodes[top]["children"].as_array().unwrap() {
        let root = root.as_u64().unwrap() as usize;
        let id = nodes[root]["extras"]["bone"].as_i64().unwrap() as i32;
        let tex_name = nodes[root]["extras"]["texture"].as_str().unwrap();
        let b = local.iter().position(|b| b.id == id).unwrap();
        let visible = !hidden(b) && local[b].tex == tex_name;

        let xf = player.world(root);
        assert_eq!(xf.zs != 0., visible, "{}: visibility on {key:?}", nodes[root]["name"]);
        if !visible {
            continue;
        }
        shown.push((xf.t[2], local[b].zindex, b));

        // the part's own child, or for a skinned part the scene node whose joints are its children
        let children = nodes[root]["children"].as_array().unwrap();
        let mesh_node = children.iter().map(|c| c.as_u64().unwrap() as usize).find(|c| nodes[*c].get("mesh").is_some()).unwrap_or_else(|| {
            let skin = glb.json["skins"].as_array().unwrap().iter().position(|s| s["joints"][0] == children[0]).unwrap();
            let node = nodes.iter().position(|n| n["skin"] == skin).unwrap();
            assert!(glb.json["scenes"][0]["nodes"].as_array().unwrap().contains(&serde_json::json!(node)));
            node
        });
        let got = player.verts(mesh_node);
        let tex = tex_named(arm, tex_name).unwrap();
        let pivot = utils::rotate(&(tex.size * world[b].pivot_pos), world[b].rot);
        assert_eq!(got.len(), world[b].vertices.len());
        if !exact {
            continue;
        }
        for (v, vert) in world[b].vertices.iter().enumerate() {
            let want = (vert.pos + pivot) * opts.scale;
            // within a twentieth of a pixel
            let off = ((got[v].0 - want.x).powi(2) + (got[v].1 - want.y).powi(2)).sqrt() / opts.scale;
            assert!(off < 0.05, "{} vertex {v} on {key:?}: {off} px off (got {:?}, want {want})", nodes[root]["name"], got[v]);
        }
    }

    // nearer the viewer (higher Z) is drawn later: the app's order is z-index, then list order
    let mut by_depth = shown.clone();
    by_depth.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut by_app = shown.clone();
    by_app.sort_by_key(|s| (s.1, s.2));
    let ids = |v: &Vec<(f32, i32, usize)>| v.iter().map(|s| s.2).collect::<Vec<_>>();
    assert_eq!(ids(&by_depth), ids(&by_app), "draw order on {key:?}");
    for pair in by_depth.windows(2) {
        assert!(pair[1].0 > pair[0].0 || pair[1].2 == pair[0].2, "parts need distinct depths");
    }
    shown.len()
}

/// Export a rig, read it back and check rest and every `step`th frame of every animation.
fn round_trip(path: &str, name: &str, step: usize) -> (Glb, Vec<String>) {
    let arm = load_skf(path);
    let opts = GltfOptions::default();
    let file = gltf_export::export(&arm, name, &opts).unwrap();
    if let Ok(dir) = std::env::var("GLTF_OUT_DIR") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(std::path::Path::new(&dir).join(format!("{name}.glb")), &file.glb).unwrap();
    }
    let glb = Glb::parse(&file.glb);
    // vertices that lost a weight to glTF's 4-joint limit can't match exactly
    let exact = !file.notes.iter().any(|n| n.contains("more than 4"));

    // images are PNGs of their textures' size
    for image in glb.json["images"].as_array().unwrap() {
        let view = &glb.json["bufferViews"][image["bufferView"].as_u64().unwrap() as usize];
        let start = view["byteOffset"].as_u64().unwrap() as usize;
        let png = &glb.bin[start..start + view["byteLength"].as_u64().unwrap() as usize];
        let decoded = image::load_from_memory(png).unwrap();
        let tex = tex_named(&arm, image["name"].as_str().unwrap()).unwrap();
        assert_eq!((decoded.width() as f32, decoded.height() as f32), (tex.size.x, tex.size.y));
    }
    // indices stay inside their meshes
    for mesh in glb.json["meshes"].as_array().unwrap() {
        let prim = &mesh["primitives"][0];
        let count = glb.json["accessors"][prim["attributes"]["POSITION"].as_u64().unwrap() as usize]["count"].as_u64().unwrap() as u32;
        let indices = glb.u32s(prim["indices"].as_u64().unwrap() as usize);
        assert!(indices.len() % 3 == 0 && indices.iter().all(|i| *i < count));
    }

    assert!(compare(&arm, &glb, None, arm.bones.clone(), &opts, exact) > 0, "the rest pose shows something");

    let mut playing = arm.clone();
    for anim in &mut playing.animations {
        anim.keyframes.retain(|kf| kf.frame >= 0);
        anim.sort_keyframes();
    }
    let exported = glb.json["animations"].as_array().cloned().unwrap_or_default();
    for (g, anim) in exported.iter().enumerate() {
        let a = playing.animations.iter().position(|a| a.name == anim["name"].as_str().unwrap()).unwrap();
        let times = glb.floats(anim["samplers"][0]["input"].as_u64().unwrap() as usize);
        assert_eq!(times.len() as i32, playing.animations[a].last_frame() + 1, "one key per frame");
        let fps = playing.animations[a].fps as f32;
        assert!((times[times.len() - 1] - (times.len() - 1) as f32 / fps).abs() < 1e-4);
        for f in (0..times.len()).step_by(step) {
            let local = playing.animate(a, f as i32, None);
            compare(&arm, &glb, Some((g, f)), local, &opts, exact);
        }
    }
    (glb, file.notes)
}

#[test]
fn pig_plays_as_in_the_app() {
    let (glb, notes) = round_trip("samples/pig.skf", "pig", 7);
    assert_eq!(glb.json["animations"].as_array().unwrap().len(), 2);
    assert!(glb.json["skins"].as_array().is_some_and(|s| !s.is_empty()), "the pig's meshes are skinned");
    println!("pig notes: {notes:?}");
}

#[test]
fn skellington_plays_as_in_the_app() {
    // rubber-hose limbs: path binds
    let (_, notes) = round_trip("samples/_skellington.skf", "skellington", 5);
    println!("skellington notes: {notes:?}");
}

#[test]
fn skellina_plays_as_in_the_app() {
    let (_, notes) = round_trip("samples/_skellina.skf", "skellina", 5);
    println!("skellina notes: {notes:?}");
}

/// Alice's atlas is large, so this one is opt-in: `cargo test --test all -- gltf_export:: --ignored`.
#[test]
#[ignore]
fn alice_plays_as_in_the_app() {
    round_trip("samples/alice.skf", "alice", 10);
}

#[test]
fn hidden_parts_and_draw_order_are_keyed_in_steps() {
    let mut arm = load_skf("samples/_skellina.skf");
    // hide a textured bone halfway through the first animation, and bring it to the front
    let bone = arm.bones.iter().find(|b| !b.tex.is_empty()).unwrap().id;
    let top = arm.bones.iter().map(|b| b.zindex).max().unwrap() + 5;
    for (element, value) in [(AnimElement::Hidden, 1.), (AnimElement::Zindex, top as f32)] {
        arm.animations[0].keyframes.push(Keyframe { frame: 3, bone_id: bone, element, value, ..Default::default() });
    }
    let opts = GltfOptions::default();
    let file = gltf_export::export(&arm, "steps", &opts).unwrap();
    let glb = Glb::parse(&file.glb);

    let anim = &glb.json["animations"][0];
    let root = glb.json["nodes"].as_array().unwrap().iter().position(|n| n["extras"]["bone"] == bone).unwrap();
    for path in ["scale", "translation"] {
        let ch = anim["channels"].as_array().unwrap().iter().find(|c| c["target"]["node"] == root && c["target"]["path"] == path).unwrap();
        assert_eq!(anim["samplers"][ch["sampler"].as_u64().unwrap() as usize]["interpolation"], "STEP", "{path}");
    }

    let mut playing = arm.clone();
    playing.animations[0].sort_keyframes();
    for f in [0, 2, 3, 4] {
        let local = playing.animate(0, f, None);
        compare(&arm, &glb, Some((0, f as usize)), local, &opts, true);
    }
}

#[test]
fn cutout_writes_alpha_tested_materials() {
    let arm = load_skf("samples/_skellina.skf");
    let blended = Glb::parse(&gltf_export::export(&arm, "a", &GltfOptions::default()).unwrap().glb);
    assert!(blended.json["materials"].as_array().unwrap().iter().all(|m| m["alphaMode"] == "BLEND"));
    let opts = GltfOptions { cutout: true, ..Default::default() };
    let cutout = Glb::parse(&gltf_export::export(&arm, "a", &opts).unwrap().glb);
    assert!(cutout.json["materials"].as_array().unwrap().iter().all(|m| m["alphaMode"] == "MASK" && m["alphaCutoff"] == 0.5));
}
