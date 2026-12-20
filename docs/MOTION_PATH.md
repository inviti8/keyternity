# Motion paths, and looping a few keys

Status: **built** (§10 says what, and what differs from the design below). Decisions
are in §9.

## 1. Why

An artist paints two flowers and a bee. The bee should fly from one flower to the
other and back, in a loop, while its wings beat.

Today that takes a column of position keys along a guessed arc, with rotation keys
to match, and re-keying all of them whenever the arc changes. The wings are 2 or 3
keys that have to be copied for the whole length of the flight.

Two features fix this:

- **Motion path** (§2–7): the artist *draws* the flight as a curve. Each point on the
  curve carries the animation parameters for that moment: how long to get there, how
  long to stay, scale, rotation, easing, draw order. Inkternity already has this for
  flip-book groups (`infinipaint/docs/design/MOTION-PATH.md`); this is the same model,
  fitted to Keyternity's bones, layers and timeline.
- **Looping a few keys** (§8): mostly exists as Looped layers
  ([TIMELINE.md](TIMELINE.md) §5.7). Two gaps make it awkward for the wings.

## 2. The model

A motion path belongs to **one bone**, in **one animation**, on **one layer**. It
sits beside that layer's generators ([TIMELINE.md](TIMELINE.md) §5.8), because it is
the same kind of thing: a procedural source for a bone's channels, evaluated with the
layer's time, blended with the layer's mode and weight, and baked to keys for export.

```rust
// AnimLayer gains `paths: Vec<MotionPath>` (at most one per bone per layer).
pub struct MotionPath {
    pub bone_id: i32,
    pub nodes: Vec<PathNode>,
    /// the last node joins the first, so the bone comes back another way
    pub closed: bool,
    pub repeat: PathRepeat,          // Once, Loop, PingPong
    /// seconds into the layer's time when travel starts
    pub start: f32,
    /// the direction the art faces, for rotation and flipping (radians; 0 = right)
    pub facing: f32,
    /// mirror the bone while it travels the other way (§3.4)
    pub flip: bool,
}

pub struct PathNode {
    pub pos: Vec2,                   // in the bone's parent space, like its position
    pub handle_in: Vec2,             // tangent offsets from `pos`; zero = a corner
    pub handle_out: Vec2,
    pub kind: NodeKind,              // Corner, Smooth (handles mirror), Cusp
    /// seconds to travel here from the previous node (the first node: from the last,
    /// when the path is closed)
    pub travel: f32,
    /// seconds to stay here before leaving
    pub hold: f32,
    pub scale: f32,                  // multiplies the bone's scale; 1 by default
    /// how much the bone turns to follow the curve here: 0 none, 1 fully, −1 reversed
    pub follow: f32,
    /// how speed changes on the way to the next node
    pub ease: Ease,                  // Linear, In, Out, InOut
    /// draw order from this node on; None leaves it alone
    pub zindex: Option<i32>,
}
```

- **Timing is per segment, in seconds**, as Inkternity ended up with. The total is
  the sum of every `travel` and `hold`. Inserting a node splits its segment's time
  by where on the curve it lands; deleting one gives its time to the next.
- **Space:** node positions are in the bone's parent space, exactly like position
  keys. A path on a child bone moves with its parent. A path on a top-level bone is
  in the scene.
- **Any bone** can have one, including IK targets: draw the arc a hand should follow
  and the arm solves to it.

## 3. What a path drives

At layer time `t`, the path gives a sample: position, scale, rotation offset and
draw order. These become values for the bone's channels on that layer, in place of
keys:

| channel | from the path |
|---|---|
| Position X, Y | the point on the curve |
| Scale X, Y | the bone's setup scale × the scale between the two nodes |
| Rotation | setup rotation + the follow rotation (§3.3) |
| Z-index | the last node passed that sets one (a step, like z-index keys) |

Scale, rotation and z-index are only driven when some node asks for them (a scale
other than 1, a follow other than 0, a z-index). Otherwise those channels are left to
keys, so a bee can still be rotated by hand on a path that only moves it.

The layer's **mode** applies as for keys: on an Override layer the path places the
bone; on an Additive layer its offset from the first node is added to what's below.
Keys on the same layer for a driven channel are ignored (the timeline greys them).
**Generators still add on top**: a Wave on Position Y makes the bee bob along its
flight.

### 3.1 Speed

Travel is by **distance along the curve**, not by the curve's parameter, so with
Linear easing the bone moves at constant speed however the handles are pulled. Each
segment keeps a small arc-length table for this. `ease` then maps time to distance:
InOut leaves a flower slowly and arrives slowly.

### 3.2 Holds

On arrival the bone stays for the node's `hold`, then leaves. Scale, rotation and
z-index hold too. A hold on the first node is a delay before setting off (on every
lap, when looping); `start` is a delay once, before the first lap.

### 3.3 Rotation

The follow rotation at a point is `follow × (tangent angle − facing)`, with `follow`
interpolated between the two nodes. At 1 the bone points along the curve; at 0 it
keeps its own rotation; in between it leans into turns. Angles are unwrapped along
the path so a loop-the-loop turns the bone once round rather than snapping back.

### 3.4 Facing

A bee flying back the way it came should not fly backwards, or upside down. With
**flip** on, the bone is mirrored (scale X negated, about `facing`) while the curve
heads the other way from `facing`, and follow rotation is measured from the mirrored
direction, so it stays upright. The flip happens at a node, never mid-segment: each
segment faces the way its chord points.

### 3.5 Repeating

| repeat | open path | closed path |
|---|---|---|
| **Once** | travels to the last node and stays | goes round once, back to the start |
| **Loop** | jumps back to the start | goes round and round |
| **Ping-pong** | there and back along the same curve | round, then round the other way |

Closed plus Loop is the bee's case when it should come back by a different route;
open plus Ping-pong when the same route will do. Both were asked for.

Path time is the layer's local time, so a **Looped layer**'s length, speed, phase
and Free-running clock all apply. The simple setup needs none of that: a path with
Loop on a Linear layer repeats for the length of the animation. As with looped
layers, a lap that doesn't fit the animation's length shows a seam warning, with a
*Fit Animation to Path* button that sets the animation's end to a whole number of
laps.

## 4. Evaluation

One pure function, tested on its own:

```rust
pub fn sample(path: &MotionPath, t: f32) -> PathSample   // pos, scale, rot, zindex, flipped
```

`layers::evaluate_in` calls it where it reads keys and generators today: for a bone
with a path on the layer, driven channels take the sample's value as `k`, then
generators add, then `blend` applies mode and weight. Nothing downstream changes: IK,
inheritance, physics, face rigs and every renderer see ordinary bone values.

Arc-length tables are derived data. They're rebuilt when a node changes and not
saved.

## 5. Drawing and editing a path

### 5.1 The tool

A **Motion Path** tool on the toolbar, enabled in Animation mode with a bone
selected.

- **Draw:** the first node is placed at the bone's current position. Each click adds
  a node; click and drag pulls out its handles. Clicking the first node closes the
  path. `Enter` or `Esc` finishes.
- **Edit**, as shapes are edited in Inkternity: drag a node to move it, drag a
  handle to bend, click the curve to insert a node, `Delete` removes one,
  double-click a node to cycle Corner / Smooth / Cusp. `Alt`-drag a handle breaks a
  smooth node into a cusp.
- **Handles are diamonds:** green for the first node, red for the last, yellow
  between, brighter when selected. A node with a hold has a ring.
- **Speed ticks:** a dot on the curve for every frame. Close dots are slow, spread
  dots are fast, a stack of dots is a hold. This is the quickest way to judge
  timing without playing.
- Scrubbing or playing with the tool active moves the bone along the path as normal.
- Dragging the *bone itself* with the Move tool, while it sits at a node, moves that
  node. Elsewhere on the path the Move tool does nothing to position, and says why.

The path draws only while its bone is selected or the tool is active, and never in
exports.

### 5.2 The inspector

With a node selected, the bone panel shows a **Motion Path** section:

- **Node:** travel (s), hold (s), scale, follow, easing, z-index (off by default).
- **Path:** closed, repeat, start, facing, flip, total length (read-only), and
  *Bake to Keys* / *Remove Path*.

Every change undoes; dragging a value or a node is one step.

### 5.3 The timeline

The bone gets a **Path** row on the path's layer. Nodes show as diamonds at their
arrival times, in the same colours; holds show as bars; repeats show faintly, as
looped layers do.

- Dragging a diamond changes that node's `travel`. Later nodes keep their own times,
  so they shift along with it (a ripple edit).
- `Alt`-drag moves a node between its neighbours without moving them: the time comes
  out of the next segment.
- Dragging the end of a hold bar changes the hold.
- Selecting a diamond selects the node in the viewport, and the other way round.

The viewport and the timeline are two views of the same numbers.

### 5.4 To and from keys

- **Path from Keys:** on a bone with position keys, makes a path with a node per
  key, travel times from the keys' frames, smooth handles through them, and removes
  the keys. For animations already made the old way.
- **Bake to Keys:** samples the path to keys (every 2 frames, as generators bake)
  and removes it.

## 6. Saving and export

- **`.skf`** saves paths with their layer. This adds to the format; nothing is
  renamed or removed.
- **Everything else bakes.** Flattening layers already samples each layer's sources
  frame by frame, and paths join that. So `.skfe`, DragonBones, glTF, frame
  sequences, spritesheets and video need no path-specific work, and runtimes never
  see a path.
- A flip (§3.4) bakes to a negative scale X stepped on a frame, which every target
  supports.

## 7. Phases

| phase | contents |
|---|---|
| **1. Data and sampling** | `MotionPath`, `sample` with arc length, easing, holds, repeat and closed paths; evaluation in `layers`; flatten and Bake to Keys; save and load; tests |
| **2. The tool** | Drawing and editing in the viewport, diamonds and handles, speed ticks, the inspector, undo |
| **3. The timeline** | The Path row, retiming by drag, holds as bars, selection in step with the viewport, seam warning and Fit Animation to Path |
| **4. Extras** | Follow rotation and flip, z-index per node, Path from Keys, docs page with screenshots |

Phase 1 is testable without any UI: build a path in a test, sample it, compare the
baked keys with the live pose. Phases 2 and 3 are where most of the work is.

**Tests:** constant speed under Linear easing whatever the handles; holds and
`start`; each repeat mode on open and closed paths, including the frame at each
turn; follow rotation unwrapping; flip only at nodes; a baked path matches the live
one on every frame; save and reload; undo of each edit.

## 8. Looping a few keys

The wings are three poses: up, level, down. They should beat for as long as the bee
flies, and never need touching again.

**What exists:** a Looped layer ([TIMELINE.md](TIMELINE.md) §5.7) has its own length
and repeats under the whole animation; *Close Loop* fixes the seam; a layer can link
a "Wing beat" animation into every bee animation. That already does the job.

**What's missing:**

- **Ping-pong.** Up, level, down wants to play back as up, level, down, level, up.
  Today that needs the mirrored keys made by hand. `PlayMode::Looped` gains
  `ping_pong: bool`: the layer's frame runs forward then backward, with no doubled
  frame at either end.
- **Getting there.** Setting up a layer, its play mode and its length is a lot of
  steps for three keys. A **Loop Selected Keys** command (timeline context menu)
  does it in one: it moves the selected keys to a new Looped layer named after the
  bone, starting at frame 0, with the length set to their span, and asks Loop or
  Ping-pong.

Both are small, and independent of motion paths. They can ship first.

## 9. Decisions

| # | question | answer |
|---|---|---|
| M1 | Inkternity's model (a path object with parameters on its nodes), rather than a curve drawn through position keys? | ✓ Yes |
| M2 | Nodes carry a hold as well as a travel time? | ✓ Yes |
| M3 | Closed paths, or ping-pong along an open one? | ✓ Both |
| M4 | Any bone, including IK targets? | ✓ Yes |
| M5 | Timing editable on the node and on the timeline? | ✓ Both views |
| M6 | Z-index per node? | ✓ Yes |
| M7 | Paths live on a layer beside generators, and bake on export? | Recommended: yes |
| M8 | Facing: a per-path *flip* that mirrors the bone on the way back, switching at nodes only (§3.4)? | Recommended: yes, off by default |
| M9 | A path replaces position keys on its layer, while generators still add? | Recommended: yes |
| M10 | Easing per segment from four presets, with a custom curve later? | Recommended: yes |
| M11 | Wings: add Ping-pong to Looped layers and a *Loop Selected Keys* command, instead of a new mechanism (§8)? | Recommended: yes, and ship it first |
| M12 | Opacity (tint alpha) per node, for fading in and out along a path? | Later, if wanted |

## 10. As built

- **Code:** `src/motion_path.rs` (data, `sample`, node insert and remove),
  `src/layers.rs` (evaluation, `set_path`, `bake_path`, `path_from_keys`, `loop_keys`),
  `src/path_ui.rs` (the canvas tool, the panel, the timeline row). Tests:
  `tests/all/motion_path.rs`, `tests/all/path_ui.rs` (the tool driven with pointer
  events through the real event loop), `tests/all/layer_loops.rs`.
- **Where a path lives:** on a layer above Base (Base holds only keys). Drawing one
  with Base active makes a layer named after the bone. A bone has one path per
  animation in practice: the tool edits the path it finds, on whichever layer.
- **Length:** an animation with no end frame lasts as long as its longest path's pass
  (`Animation::last_frame`), so a path alone plays.
- **The tool** is `Tool::MotionPath` (`M`). The path draws whenever its bone is
  selected in Animation mode, and is edited with the tool. The panel is at the top of
  the bone panel while the tool is active, and at the bottom otherwise.
- **The timeline:** paths show on their layer's row of the layer stack, not on a row
  of their own under the bone.
- **Easing** is four presets (`Ease`), applied to distance along the segment.
- **Flip** mirrors scale X for art facing left or right, and scale Y for art facing
  up or down.
- **Z-index** before the first node that sets one is left alone on the first pass;
  a looping path starts each later pass with the order it ended on. On a ping-pong,
  a stretch has the same order both ways.
- **Linked layers** don't play the paths of the animation they link.

**Not yet:**
- §5.1's last point: the Move tool on a bone with a path still writes position keys,
  which the path then ignores. Move nodes with the Motion Path tool.
- Opacity per node (M12), custom easing curves (M10).
