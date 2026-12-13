# Skinning

Skinning binds a mesh to bones so the art bends when the bones move. **Bind to Skeleton** does it in one click, with weights taken from each bone's envelope, and you can then refine the weights by hand.

## Before you start

- The texture needs a mesh with enough vertices to bend. See [Meshes](/rigging/meshes). Finish the mesh first: **Trace** and **Reset** remove a mesh's binds.
- You need skeleton bones under the art. By default, the skeleton is every bone without a texture. See [Bones](/rigging/bones).
- Bones with a length give better weights than point bones, because a length follows a limb.

A few terms used on this page:

- A **bind** links a mesh to one bone and holds a weight for each vertex that the bone moves.
- A **weight** is how much a bone moves a vertex, from 0 (not at all) to 1 (fully).
- An **envelope** is the area around a bone that it influences.

## Bind to Skeleton

![Bind to Skeleton and Clear All Binds in the Bone panel](/img/mesh-panel.png)

1. Select the mesh: the bone that shows the texture. You can select several meshes to bind them all.
2. In the bone panel, open **Mesh Deformation**.
3. Next to **Skin**, click **Bind to Skeleton**.

In one step, this:

- turns on **Bind Pose** for the mesh
- adds a bind for each skeleton bone within reach
- weights every vertex from the bones' envelopes

Nothing moves when you bind. The mesh starts to deform when a skeleton bone moves; use [Pose mode](#test-the-deformation-in-pose-mode) to try it.

Run **Bind to Skeleton** again after you add bones or change bone lengths. Vertices that you weighted by hand keep their weights.

Binding uses the rest pose, so the skin controls are unavailable in the **Pose** tab. Switch to the **Armature** or **Animation** tab.

### After binding

Once a mesh is skinned, more controls appear under **Skin**:

| Control | What it does |
|---|---|
| **Envelope Weights** | While ticked, the weights follow the bones' envelopes and update when envelopes, lengths or the setup pose change. Untick it to keep the current weights as plain hand weights. |
| **Max Influences** | The most bones that can move one vertex, from 1 to 8. The default is 4, which is what game runtimes usually support. |
| **Add Bones in Reach** | Binds every skeleton bone whose envelope reaches this mesh. |
| **Hand-weighted: N** | How many vertices have weights you edited by hand. Envelope updates leave them alone. **Unlock Selected** and **Unlock All** hand them back to the envelopes. |
| **Outside every envelope: N** | Vertices that sit outside every bone's envelope, so they follow their nearest bone fully. **Select** selects them. |

If any vertices were outside every envelope, a message tells you how many after binding. To fix them, widen an envelope or weight them by hand.

**Bind to Skeleton** refuses a mesh that has path binds, and a rig with no skeleton bones. If your rig has no untextured bones, tick **Deform** on the bones that should skin the mesh.

## Envelopes

Every bone has an envelope. It has an inner and an outer radius at each end of the bone: the bone has full influence inside the inner radius, and the influence fades out to nothing at the outer radius. A bone without a length has a round envelope.

A vertex inside several envelopes is shared between those bones, which is what makes a joint bend smoothly.

### Envelope settings

Select a bone and open **Envelope** in the bone panel.

| Setting | What it does |
|---|---|
| **Deform** | This bone is part of the skeleton and skins meshes. On by default for bones without a texture. |
| **Head** | The inner (**In**) and outer (**Out**) radius, in pixels, at the bone's head. Bones without a length use only these. |
| **Tail** | The inner and outer radius at the bone's tail. |
| **Falloff** | How influence fades between the inner and outer radius: **Linear**, **Smooth**, **Fast Out** or **Slow Out**. |
| **Absolute** | Full influence anywhere inside the outer radius. For rigid pieces like a hand or a sword. |
| **Copy** / **Paste** | Copy this bone's envelope to another bone, for example from a left limb to the right one. |

### The Envelope tool

![Envelopes shown on the canvas](/img/envelopes.png)

*The Envelope tool with **Show All** on: each bone's envelope is drawn over the art.*

The Envelope tool shows envelopes on the canvas and lets you resize them by dragging.

1. Press <kbd>Shift</kbd>+<kbd>E</kbd>, or click **Envelope** in the toolbar.
2. Select a bone. Its envelope is drawn around it, with diamond handles at each end.
3. Drag a diamond to resize the inner or outer radius at that end. Hold <kbd>Shift</kbd> to size both ends together.

While the tool is active:

- With a bone selected, every mesh it skins shows that bone's weight on each vertex, from blue (none) to red (full). White rings mark vertices weighted by hand.
- With a mesh selected, the envelopes of the bones that skin it are shown, and each bind is labelled on its bone with its bind number. Click a label to select that bind in the bone panel.
- **Show All** in the tool options shows every deforming bone's envelope, to check how they overlap at joints.

The tool does not move bones. Handles can be dragged in the **Armature** tab, not while posing or animating.

## Paint Weights

![The Paint Weights tool and its options](/img/paint-weights.png)

*Paint Weights: the options above the canvas choose the bone, the mode (Add, Subtract, Smooth, Lasso), the radius and the strength.*

Paint Weights brushes one bone's weight onto the mesh. It works on a mesh skinned with Bind Pose, so run **Bind to Skeleton** first.

1. Select the mesh.
2. Press <kbd>Shift</kbd>+<kbd>W</kbd>, or click **Paint Weights** in the toolbar. The options appear on a second toolbar row.
3. Pick the bone to paint in **Bone**. The list holds the mesh's binds.
4. Paint over the mesh. It shows the bone's weight from blue (none) to red (full), and white rings mark vertices weighted by hand.

| Option | What it does |
|---|---|
| **Add** | Raises the bone's weight under the brush. |
| **Subtract** | Lowers the bone's weight under the brush. The other bones take it up. |
| **Smooth** | Evens out the bone's weight with the neighbouring vertices. |
| **Lasso** | Draw an outline instead of brushing. On release, every vertex inside goes fully to the bone (**Add**), leaves it (**Subtract**), or has its weight smoothed (**Smooth**). |
| **Radius** | The brush radius in screen pixels. |
| **Strength** | How fast the brush changes weights. Weight fades toward the edge of the brush. |

| Key | Effect |
|---|---|
| <kbd>Shift</kbd> (hold) | Smooth |
| <kbd>Ctrl</kbd> (hold) | Swap Add and Subtract |
| <kbd>[</kbd> and <kbd>]</kbd> | Make the brush smaller or larger |

Each stroke is one undo step. Vertices you paint count as hand-weighted, so envelope updates leave them alone.

To paint a bone that is not in the **Bone** list, add a bind for it first (see below, or use **Add Bones in Reach**).

::: tip
Painting works in the **Pose** tab too, so you can bend a joint and fix its weights while you look at the result.
:::

## Hand weights and normalization

You can also set weights with sliders in the bone panel.

1. Select the mesh and open **Mesh Deformation**.
2. Pick a bind in the **Binds** list. **Bone** shows which bone it belongs to.
3. Under **Weights**, each vertex of the bind has a row with its number and a slider from 0 to 1.

When a vertex is selected, its **Bind Weights** are listed under it as well, one slider for each bind the vertex is in.

On a mesh that uses Bind Pose, hand weights are normalized: each vertex's weights always total 100%. Raising one bone's weight lowers the others, and lowering it gives the difference to the others.

To make the rows easier to match to the canvas, each vertex of the selected bind gets its own color, shown as a swatch on its row: a pale tint means weight 0, full color means weight 1. Hovering a vertex on the canvas highlights its row, and hovering a row enlarges its vertex. This is the **Color bind vertices by weight** setting under **Rendering** in Settings.

### Add a bind by hand

1. In the **Binds** list, choose **[New]**.
2. Click **Set Bone**, then click the bone in the **Armature** panel.
3. Turn on **Edit Vertices**, then double-click vertices to add them to the bind. Double-click a vertex again to remove it.

On a mesh that uses Bind Pose, a vertex you add goes fully to that bind's bone, and a vertex you remove gives its weight to the other bones.

## Clear All Binds

To start the skinning over:

1. Select the mesh, or several meshes.
2. In **Mesh Deformation**, click **Clear All Binds**. The button shows once a mesh has binds.
3. Confirm.

This removes every bind of the selected meshes, with their envelope and hand-painted weights, and turns Bind Pose off for them. The art stays as drawn. **Bind to Skeleton** skins them again.

## Bind Pose skinning

Bind Pose skinning is standard, 3D-style skinning. Each vertex follows each of its bones relative to where that bone was when the mesh was bound. That means:

- a vertex blended across several bones stays exactly where you drew it at rest
- you can edit weights freely without vertices moving
- the bind pose always follows the setup pose: moving a bone in the **Armature** tab does not deform the mesh. Deformation shows when you pose or animate.

**Bind to Skeleton** turns Bind Pose on for you. You can also set it yourself in **Mesh Deformation**, on the **Bind Pose** row:

- **Set** uses Bind Pose skinning for the selected mesh. It is best turned on before you add vertices to binds.
- **All** uses it for every mesh in the rig that has binds, then reports how many meshes were converted and which were skipped.
- **Clear** (shown next to **On** once it is set) goes back to classic binds. Vertices blended across several bones may shift.

These buttons are unavailable in the **Pose** tab.

### Helper bones

Bind Pose works by adding helper bones, one for each bone a mesh is bound to. They appear greyed out in the **Armature** panel under their bone, with names in the form `bone__bind__mesh`.

Helper bones are managed automatically and cannot be edited. Leave them alone; they are removed when they are no longer needed.

### The classic binds warning

Without Bind Pose, a mesh uses classic binds. Classic binds place a vertex that is in more than one bind out of position. When a mesh has such vertices, the **Warnings** list says how many and tells you to turn on Bind Pose for that mesh.

## Path binds

A bind can be a path instead of a weight. Tick **Pathing** on a bind and its vertices follow that bind along a path formed with the adjacent binds.

- **Pathing** appears once the bind has vertices.
- A mesh cannot have a single bind that is a path; a warning says so.
- Path binds and Bind Pose do not mix. A mesh with path binds cannot use Bind Pose or **Bind to Skeleton**, and **Pathing** is unavailable on a mesh that uses Bind Pose.

## Test the deformation in Pose mode

Pose mode lets you move bones freely to see how meshes deform, without making an animation and without changing the rest pose.

1. Click the **Pose** tab, between **Armature** and **Animation**.
2. Move and rotate bones. Skinned meshes deform as you go.
3. Click **Armature** or **Animation** to leave. Every bone goes back to where it was.

Pose mode edits are not kept in undo history, and saving always saves the rest pose.

If a joint pinches or a vertex is left behind, adjust the envelopes or paint the weights, then pose again.
