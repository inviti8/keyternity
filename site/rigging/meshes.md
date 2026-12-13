# Meshes

A mesh is the set of vertices and triangles that a texture is drawn on. Give a texture a finer mesh when the art needs to bend, and keep the default one when it only needs to move, rotate and scale as a whole.

## When a texture needs a mesh

Every bone that shows a texture starts with the simplest possible mesh: the image rectangle, with a vertex at each corner. That is enough for rigid pieces such as a head, a hand or a prop.

Make a finer mesh when:

- the art should bend across several bones, such as an arm, a tail or hair (see [Skinning](/rigging/skinning))
- you want to sculpt shapes on it, such as mouths and blinks (see [Shapes and the face rig](/animation/shapes-and-face-rig))
- the texture has a lot of empty space around the art and you want the mesh to follow the outline

A bone with an edited mesh shows a mesh icon in the **Armature** panel (its tooltip reads "Contains mesh").

## Start editing a mesh

![The Mesh Deformation section of the Bone panel](/img/mesh-panel.png)

1. Select a bone that has a texture.
2. In the bone panel, open **Mesh Deformation**.
3. Click **Edit Vertices**, or press <kbd>V</kbd>.

While you edit, the mesh's vertices and edges are drawn over the art, and the mesh actions **Trace**, **Center**, **Reset** and **Re-triangulate** appear in the toolbar above the canvas. Click **Finish Editing** (or press <kbd>V</kbd> again) when you are done.

Picking the **Pen** or **Eraser** tool also turns vertex editing on.

## The mesh tools in the toolbar

![A mesh being edited, with its vertices shown](/img/mesh-edit.png)

*While you edit vertices, the toolbar gains the mesh actions on the right: Trace, Center and Reset, with Re-triangulate below.*

| Button | Shortcut | What it does |
|---|---|---|
| **Pen** | <kbd>K</kbd> | Draws new edges and new area on the mesh |
| **Eraser** | <kbd>Shift</kbd>+<kbd>K</kbd> | Removes vertices and edges |
| **Trace** | | Builds a mesh from the shape of the art |
| **Center** | | Moves the mesh so it is centred on its bone |
| **Reset** | | Puts the mesh back to the image rectangle |
| **Re-triangulate** | | Replaces the triangles with an automatic triangulation |

**Pen** and **Eraser** are available when the selected bone has a texture. The four actions show only while you are editing vertices. The active tool's options sit at the right end of the toolbar.

The shortcuts can be changed in [Settings and shortcuts](/more/settings-and-shortcuts).

## Trace: build a mesh from the art

**Trace** follows the real outline of the art, including inward curves, separate pieces and holes. It never puts triangles over transparent areas, and it fills the inside with evenly sized triangles.

1. Select the textured bone and turn on **Edit Vertices**.
2. Click **Trace** in the toolbar. The mesh is traced straight away, and the Trace options appear at the right of the toolbar.
3. Adjust the options. The mesh is traced again each time you change a value, so you see the result as you go.
4. Click **Trace** again to finish and hide the options.

| Option | What it does |
|---|---|
| **Outline** | Traces just the outline, with no vertices inside, so you can cut the shape out and draw its topology yourself. The inside is still split into triangles between the outline vertices, because a mesh is made of triangles. **Density** is hidden while this is ticked. |
| **Detail** | How closely, in pixels, the outline follows the art. Lower is more faithful; higher uses fewer vertices. |
| **Padding** | How far, in pixels, the outline sits outside the art, so soft edges stay inside the mesh. |
| **Density** | The target size, in pixels, of the triangles inside the mesh. Smaller gives more vertices to bend with. 0 gives an outline-only mesh. |
| **Alpha** | The alpha threshold: pixels at least this opaque (1 to 255) count as art. |

Each time you start Trace, **Detail**, **Padding** and **Density** begin at defaults that suit the size of the texture.

If Trace reports that it found no art in the texture, lower **Alpha**.

::: warning
Trace replaces the whole mesh and removes its binds. If the mesh has binds, Keyternity asks before it continues. Trace first, then skin.
:::

## Edit the mesh by hand

The triangles you make are the mesh. Keyternity never re-triangulates the whole mesh behind your back, so hand-built and imported topology survives editing.

With **Edit Vertices** on and any tool other than Pen or Eraser:

- **Move a vertex:** drag it.
- **Move an edge or a triangle:** drag it. Its vertices move together.
- **Add a vertex:** click inside a triangle or on an edge. Only the triangle it lands in is split (into three), or the triangles on that edge (into two each). The rest of the mesh is untouched.
- **Dissolve a vertex:** right-click it. The vertex is removed and the gap is filled from its neighbours.
- **Remove a triangle:** right-click it. This leaves a hole.

A mesh must keep at least one triangle. Keyternity refuses an edit that would remove the last one.

When a vertex is selected, the bone panel shows its **Position** and its texture coordinates **U** and **V**, which you can type in or drag.

## The Pen tool

The Pen draws edges onto the mesh, a point at a time. Use it to cut the mesh where you want an edge (a mouth line, an elbow crease) or to grow the mesh outward.

1. Select the textured bone and press <kbd>K</kbd>, or click **Pen** in the toolbar.
2. Click to place points. Each point is joined to the last one.
3. Right-click to end the cut. Your next click starts a new cut.
4. Press <kbd>Enter</kbd> to apply every cut as one undo step, or <kbd>Esc</kbd> to cancel them.

What a cut does depends on where you draw it:

- A cut **across the mesh** splits the triangles it crosses.
- A **closed loop outside the mesh** becomes new mesh area. To close a loop, click its first point again.
- A cut **out from the edge of the mesh and back** fills the area between the cut and the mesh.
- A closed loop inside a hole fills it. A single line across a hole does not: holes stay holes.

A live preview shows the result before you apply it. New faces are tinted green, and parts of a cut that would produce nothing are drawn in dim red and dropped when you apply.

| Key | Effect |
|---|---|
| <kbd>Enter</kbd> | Apply the cuts |
| <kbd>Esc</kbd> | Cancel the cuts |
| Right-click | End the current cut |
| <kbd>Backspace</kbd> | Remove the last point |
| <kbd>Shift</kbd> (hold) | Place freely, without snapping |
| <kbd>Ctrl</kbd> (hold) | Snap to the midpoint of an edge |
| <kbd>C</kbd> | Turn the 45° lock on or off |

The tool options have two toggles: **Snap** (snap to vertices and edges) and **45°** (keep new segments at multiples of 45°).

::: warning
Switching to another tool discards cuts you have not applied. Press <kbd>Enter</kbd> first.
:::

If the Pen reports that it cannot cut the mesh, the mesh overlaps itself, or repeats a point, in texture space.

## The Eraser tool

The Eraser removes vertices and edges.

1. Select the textured bone and press <kbd>Shift</kbd>+<kbd>K</kbd>, or click **Eraser** in the toolbar.
2. Hover over a vertex or an edge. What would be erased is highlighted in red.
3. Click to erase it, or drag to erase everything the cursor passes over. Each stroke is one undo step.

Pick the mode in the tool options:

- **Dissolve** (the default) removes the vertex or edge but keeps the surface: the gap is filled from its neighbours.
- **Delete** removes the vertex or edge and the triangles that use it, leaving a hole.

Hold <kbd>Ctrl</kbd> to swap the two modes for one stroke.

Right-clicking with the other tools is a shortcut for the same two things: right-click a vertex to dissolve it, or a triangle to remove it.

## Center, Reset and Re-triangulate

- **Center** moves the vertices so the mesh is centred on its bone.
- **Reset** puts the mesh back to the image rectangle. It also removes the mesh's binds, and it does not ask first. Reset is unavailable while a bind is selected in the bone panel.
- **Re-triangulate** keeps your vertices and replaces the triangles with an automatic triangulation. Keyternity asks first, because hand-made topology is lost. It is refused if no triangle would cover an opaque pixel of the texture.

## Mesh display settings

How meshes are drawn is set in **Settings**, under **Rendering**:

| Setting | What it does |
|---|---|
| **Mesh edges** | The line style: **Dotted**, **Dashed** or **Solid** |
| **Mesh edge width (pixels)** | How thick the edges are, from 1 to 4 |
| **Mesh vertex size (x center point)** | The size of the vertex markers, from 0.1 to 3. Lower it when a dense mesh crowds at low zoom |
| **Mesh edge outline** | A faint dark outline along the edges, so they stay visible on light and dark art |
| **Color bind vertices by weight** | Gives each vertex of the selected bind its own color (see [Skinning](/rigging/skinning)) |

Edges are easy to click however thin they are drawn. The mesh colors (**Mesh Base**, **Mesh Edge** and **Bound Vertex**) are in the **Colors** list in Settings.

## Next step

A mesh does not bend until it is bound to bones. Continue with [Skinning](/rigging/skinning).
