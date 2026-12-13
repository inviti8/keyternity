# Bones

Bones are the parts of a rig that you move. This page covers creating bones, arranging them in a hierarchy, and moving, rotating, scaling and sizing them on the canvas.

A bone can show a texture, or it can have none and act as a joint that other bones follow. Bones without a texture are the skeleton that [skinning](/rigging/skinning) uses to bend meshes.

## Create bones

### New Bone

1. In the **Armature** panel, click **New Bone**.
2. Type a name and press <kbd>Enter</kbd>.

With no bone selected, the new bone is added at the top level. With a bone selected, the new bone is added below it, under the same parent.

### Extrude

![The canvas toolbar](/img/toolbar.png)

*Extrude is the fourth button, after Move, Rotate and Scale.*

Extrude builds a skeleton one bone at a time.

1. Select the bone the new one should hang from.
2. Press <kbd>B</kbd>, or click **Extrude** in the canvas toolbar.
3. A child bone appears just off the selected bone's point, or on its tail if the bone has a length. It is selected, with the Move tool active.
4. Drag the new bone into place.
5. Press <kbd>B</kbd> again to continue the chain.

With no bone selected, Extrude adds a top-level bone in the middle of the view.

### New Parent

To put a new bone above an existing one, right-click the bone in the **Armature** panel and choose **New Parent**. If several bones are selected, they all go under the new parent.

### Copy, paste and delete

- Right-click a bone and choose **Copy Bone**, then right-click another bone and choose **Paste Bone**. <kbd>Ctrl</kbd>+<kbd>C</kbd> and <kbd>Ctrl</kbd>+<kbd>V</kbd> do the same for the selected bone.
- To delete a bone, select it and press <kbd>Backspace</kbd>, click the bin icon at the top of the **Bone** panel, or right-click it and choose **Delete**. Keyternity asks you to confirm.

::: warning
Deleting a bone also deletes all of its children.
:::

## The hierarchy

The **Armature** panel shows the bones as a tree. A child bone follows its parent: move, rotate or scale the parent and the child goes with it.

### Select bones

- Click a bone in the list or on the canvas.
- <kbd>Ctrl</kbd>+click adds a bone to the selection. <kbd>Shift</kbd>+click selects a range in the list.
- <kbd>Z</kbd> and <kbd>X</kbd> step through the list (**Next Bone** and **Previous Bone**).
- Click an empty part of the canvas or press <kbd>Esc</kbd> to clear the selection.

Selecting a bone unfolds its parents in the list so you can see it.

### Fold and unfold

Click the arrow beside a bone that has children to fold or unfold them. <kbd>C</kbd> does the same for the selected bone.

### Reparent and reorder

Drag a bone in the list and watch the highlight on the bone you are pointing at:

- A box around the bone: drop to make the dragged bone its child.
- A line above the bone: drop to place the dragged bone just above it, under the same parent.

Reparenting keeps bones in place. The dragged bone keeps its position, rotation and scale on the canvas, so neither it nor its children move, even when the new parent is rotated or scaled.

You cannot drop a bone onto one of its own children.

### Group color

The color button at the top of the **Bone** panel sets a color for the bone and its children, used for their lines in the hierarchy. Set the alpha to 0 to go back to the default color.

## The transform gizmo

![The transform gizmo on a selected bone](/img/gizmo.png)

*The gizmo: the bone's point in the middle, red and green arrows for X and Y, the ring for rotation, and a box on each arrow for scale.*

When exactly one bone is selected, it carries a gizmo on the canvas. Each part of the gizmo does one thing:

| Drag this | To do this |
| --- | --- |
| The point in the middle | Move the bone. |
| An arrow | Move the bone on X or Y only. |
| The ring | Rotate the bone. |
| A box | Scale the bone along one of its own axes. Hold <kbd>Shift</kbd> to scale both axes together. |

The part you press owns the whole drag. Only the handles take the cursor, so you can still click anything else on the canvas.

You can also drag on an empty part of the canvas to use the active tool: **Move** (<kbd>Q</kbd>), **Rotate** (<kbd>W</kbd>) or **Scale** (<kbd>E</kbd>). With several bones selected, this is how you transform them together.

While you drag, the right end of the toolbar shows the modifier keys you can hold:

- Moving: hold <kbd>Ctrl</kbd> for **Snap X/Y**.
- Rotating: hold <kbd>Ctrl</kbd> to snap the angle to steps. The step is **Rotation snap step (degrees)** in **Settings > Editing**.
- Scaling: hold <kbd>Shift</kbd> for **Maintain aspect ratio**, and <kbd>Ctrl</kbd> for **Snap X/Y**.

The current angle or scale is shown beside the cursor.

You can type exact values in the **Bone** panel under **Position:**, **Scale:** and **Rotation:**.

::: tip
The gizmo's size is set by **Gizmo radius:** and **Center point radius:** in **Settings > Editing**.
:::

A bone whose position and rotation are controlled by inverse kinematics has no gizmo. Move its IK target instead. See [Inverse kinematics](/rigging/ik).

## Bone length and the tail handle

A bone can have a length. A bone with a length is drawn as a blade from its head, where it pivots, to its tail. A bone with a length of 0 is a point.

Length matters for two things: Extrude places the next bone on the tail, and [skinning](/rigging/skinning) uses the length to shape the bone's envelope.

Length belongs to the rest pose. Set it on the **Armature** tab; it cannot be changed while animating.

To give a bone a length:

- Type a value in **Length:** in the **Bone** panel, or
- Click **To child**. This sets the length to the distance to the bone's first child.

To change the length on the canvas:

1. On the **Armature** tab, select one bone that already has a length. A handle appears on its tail.
2. Drag the tail handle. The length changes along the bone's own axis, so neither the bone nor its art turns.
3. Hold <kbd>Ctrl</kbd> while dragging to aim the bone at the cursor as well. This turns the bone and its art.

::: tip
**To child** only sets the length. If the bone does not point at its child, <kbd>Ctrl</kbd>+drag the tail handle onto the child to aim it.
:::

## Pivots

A bone with a texture has a pivot: the placement of the art relative to the bone. Adjusting the pivot lets you put the bone at a joint, such as a shoulder, while the art stays where it was drawn.

To edit the pivot on the canvas:

1. Select a bone that has a texture. A small **Bone** | **Pivot** switch appears at the top of the canvas.
2. Click **Pivot**, or press <kbd>R</kbd>.
3. Move, rotate or scale as usual. The art changes; the bone stays put.
4. Click **Bone** or press <kbd>R</kbd> again to go back.

You can also type values in **Pivot Position:**, **Pivot Scale:** and **Pivot Rotation:** under **Texture & Visuals** in the **Bone** panel.

## Visibility and lock

Each bone has two toggles, shown as icons on its row in the **Armature** panel and at the top of the **Bone** panel.

### Visibility

Click the eye icon, or untick **Visible** in the **Bone** panel, to hide a bone and its children.

- On the **Armature** tab, this changes the rest pose.
- On the **Animation** tab with a frame selected, it keys visibility at that frame, so the bone switches on or off there. A diamond beside **Visible** shows whether visibility is keyed on the current frame; click an empty diamond to key the current state.
- If no frame is selected, or the bone is locked, the change applies to the rest pose instead. The **Bone** panel says so under the checkbox.

A bone that is visible itself but hidden by a parent is shown dimmed in the list.

### Lock

Click the lock icon to lock a bone. Edits to a locked bone are not recorded in animations.

## Show textured bones as attachments

By default every bone is drawn the same way. To keep the skeleton visually apart from the art:

1. Open **Settings > Rendering**.
2. Tick **Show textured bones as attachments**.
3. Click **Apply**.

Bones that show a texture are now drawn as a small dot with a thin line to their parent, instead of a full bone. The dot's color is **Attachment Point** in **Settings > Colors**.

## Related settings

- **Bone translucency:** in **Settings > Editing** sets how transparent the bones you have not selected are.
- **Select exact bone in click** in **Settings > Miscellaneous**: by default, clicking a bone named "Texture" on the canvas selects its parent. Tick this to select the bone itself.

See [Settings and shortcuts](/more/settings-and-shortcuts).
