# The interface

This page is a tour of the Keyternity window: the startup window, the top bar, the mode tabs, the panels around the canvas and the tools for moving around it.

## The startup window

![The startup window, with the Samples list open](/img/startup.png)

The startup window appears when the app starts. It has three columns.

**Left**

- **New**: start an empty rig. If the rig you have open has unsaved changes, save it first.
- **Import**: open a rig (`.skf`), a Photoshop file (`.psd`) or a DragonBones rig (`_ske.json`).
- **Samples**: show the sample rigs **Skellington**, **Skellina**, **Alice** and **Pig**. Click one to open it. Hover over one for a short description.

**Middle**

The files you opened or saved recently, each with a thumbnail. Click a file to open it. Hover over a file to show three buttons on its right:

- **Open folder**: show the file in your file manager.
- **Delete file**: delete the file from disk, after a confirmation.
- **Remove from list**: take the file off the list without deleting it.

**Right**

Links to the **User Documentation** and the **Starter Guide**, **Keyternity on GitHub**, **Check for Update** with your current version below it, and the **Language** dropdown.

To come back to the startup window later, choose **File > Startup**. A back arrow at the top of the left column returns you to the rig you had open.

## The top bar

### File

![The File menu](/img/file-menu.png)

| Item | What it does |
| --- | --- |
| **Open** | Open a `.skf`, `.psd` or DragonBones `_ske.json` file. |
| **Save** | Save the rig. The first time, you choose where. |
| **Save As** | Save the rig under a new name. |
| **Export** | Open the Export window. See [Exporting](/export/export). |
| **Export Again** | Repeat the last frame sequence or spritesheet export to the same place. It appears after you have made one. |
| **Startup** | Show the startup window. |

You can also drag a `.skf` or `.psd` file onto the window to open it.

### Edit

**Undo**, **Redo**, **Copy** and **Paste**. Copy and paste work on the selected bone or on the selected keyframes, whichever you clicked last.

### View

![The View menu](/img/view-menu.png)

- **Zoom In** and **Zoom Out**.
- **Show Render Cameras** / **Hide Render Cameras** and **Add Render Camera**. Render cameras frame what the image and video exports render. See [Frame sequences](/animation/frame-sequences).
- **Face Rig Panel**: open the panel that poses a face rig. See [Shapes and the face rig](/animation/shapes-and-face-rig).

### Settings

Opens the Settings window. See [Settings and shortcuts](/more/settings-and-shortcuts).

### Help

- **User Docs** and **Dev Docs** open the documentation in your browser.
- **Binary Folder** opens the folder the app is installed in.
- **Config Folder** opens the folder that holds your settings, the autosave file and the crash log.

### Feedback

![The Feedback window](/img/feedback-window.png)

Opens a window where you can type a suggestion or a bug report, then send it with **Email support** or **Open as GitHub issue**. See [Support](/more/support).

### Warnings

When the rig has something that needs your attention, a count with a warning sign appears at the right end of the top bar. Click it to open the **Warnings** list. Bone and style names in the list are clickable and take you to the item.

## The mode tabs

![The Armature, Pose and Animation tabs](/img/mode-tabs.png)

Three tabs sit at the top of the canvas: **Armature**, **Pose** and **Animation**.

- **Armature**: edit the rig itself. What you do here changes the rest pose, the pose every animation starts from.
- **Pose**: move bones freely to test how the rig and its meshes behave, without changing the rest pose. Leaving the tab puts every bone back. Pose edits are not kept in the undo history, and saving always saves the rest pose.
- **Animation**: opens the timeline. Edits to a bone are recorded as keyframes on the selected frame of the selected animation.

Press <kbd>A</kbd> to switch the Animation tab on and off.

## The panels

![The main window with its areas numbered](/img/overview.png)

*1 Top bar, 2 Armature panel, 3 Canvas toolbar, 4 Mode tabs, 5 Canvas, 6 Bone panel. The timeline appears along the bottom in Animation mode.*

### Armature panel

![The Armature panel](/img/armature-panel.png)

The **Armature** panel lists every bone in the rig as a tree. Children are indented under their parent.

- **New Bone** adds a bone.
- **👕 Styles** lists the rig's styles. Click a style to switch it on or off, or choose **[Setup]** to open the Styles window. See [Textures and styles](/rigging/textures-and-styles).
- Click a bone to select it. Hold <kbd>Ctrl</kbd> and click to add a bone to the selection, or hold <kbd>Shift</kbd> and click to select a range.
- Click the selected bone again to rename it.
- Right-click a bone for **Rename**, **Delete**, **Copy Bone**, **Paste Bone** and **New Parent**.
- Drag a bone to reorder it or to give it a new parent.
- Each row has an eye icon that toggles the bone's visibility and a lock icon that stops edits to the bone from being recorded in animations.
- Small icons after a bone's name show that it has a texture, a mesh, an IK constraint, or that it is an IK target. Hover over an icon to see what it means.

Render cameras are listed under the bones, in **Render Cameras**.

The hierarchy is covered in [Bones](/rigging/bones).

### Bone panel

![The Bone panel with a bone selected](/img/bone-panel.png)

The **Bone** panel shows the properties of the selected bone: **Name:**, **Visible**, **Position:**, **Scale:**, **Rotation:** and **Length:**, followed by sections that fold open:

- **Texture & Visuals**: the bone's texture, pivot, **Z-Index:** and **Tint:**.
- **Mesh Deformation** and **Shapes**, for bones with a texture. See [Meshes](/rigging/meshes).
- **Inverse Kinematics**. See [Inverse kinematics](/rigging/ik).
- **Envelope**. See [Skinning](/rigging/skinning).
- **Physics**. See [Physics](/rigging/physics).

Number fields can be typed into, or dragged left and right to change the value.

The same panel shows other things depending on what you clicked last: the **Keyframe** settings when a keyframe is selected, and the **Render Camera** settings when a render camera is selected. With nothing selected it lists a few shortcuts for moving through the bone list.

### Canvas

The canvas is the large area in the middle where the rig is drawn.

- Click a bone or its art to select it. Click an empty area to clear the selection.
- The selected bone shows a transform gizmo. See [Bones](/rigging/bones#the-transform-gizmo).
- Hover over a bone to see its name beside the cursor.

Two small boxes sit at the bottom of the canvas and expand when you hover over them:

- On one side, display toggles: **Textures**, **Points**, **Kites**, **Mesh Wires** and **Rects**. Click one to show or hide that part of the drawing.
- On the other side, a camera box with the view's **X** and **Y** position and its zoom, which you can type into.

### Canvas toolbar

![The canvas toolbar](/img/toolbar.png)

*The canvas toolbar, left to right: Move, Rotate, Scale, Extrude; Pan, Zoom, Fit; Pen, Eraser; Envelope, Paint Weights; Render Cameras.*

The toolbar runs along the top of the canvas. Hover over a button to see its name, its shortcut and a description.

| Group | Tools |
| --- | --- |
| Transform | **Move** (<kbd>Q</kbd>), **Rotate** (<kbd>W</kbd>), **Scale** (<kbd>E</kbd>), **Extrude** (<kbd>B</kbd>) |
| Navigation | **Pan** (<kbd>H</kbd>), **Zoom**, **Fit View** (<kbd>Home</kbd>) |
| Mesh topology | **Pen** (<kbd>K</kbd>), **Eraser** (<kbd>Shift</kbd>+<kbd>K</kbd>) |
| Skinning | **Envelope** (<kbd>Shift</kbd>+<kbd>E</kbd>), **Paint Weights** (<kbd>Shift</kbd>+<kbd>W</kbd>) |
| Cameras | **Render Cameras** |

While you are editing a mesh's vertices, four more buttons appear: **Trace**, **Center**, **Reset** and **Re-triangulate**.

The active tool's options appear at the right end of the toolbar. For example, the Zoom tool shows the zoom level as a percentage, and the Pen tool shows **Snap** and **45°**.

Pen and Eraser need a selected bone that has a texture. See [Meshes](/rigging/meshes) for the mesh tools and [Skinning](/rigging/skinning) for Envelope and Paint Weights.

### Timeline

![The timeline in Animation mode](/img/timeline.png)

The timeline opens along the bottom of the window when you click the **Animation** tab. It holds the list of animations, the playback controls and the keyframe rows. See [Timeline and layers](/animation/timeline-and-layers) and [Keyframes](/animation/keyframes).

## Moving around the canvas

| To do this | Do this |
| --- | --- |
| Pan | Drag with the right mouse button, in any tool. Or choose **Pan** (<kbd>H</kbd>) and drag with the left button. |
| Zoom | Turn the scroll wheel over the canvas. The point under the cursor stays where it is. |
| Zoom in steps | Press <kbd>=</kbd> to zoom in and <kbd>-</kbd> to zoom out, or use **View > Zoom In** and **Zoom Out**. |
| Zoom with the Zoom tool | Choose **Zoom**, then click to zoom in, <kbd>Alt</kbd>+click to zoom out, or drag left and right. |
| Set an exact zoom | Choose **Zoom** and type a percentage at the right end of the toolbar. 100% is the zoom of a new rig. |
| Frame the rig | Click **Fit View** or press <kbd>Home</kbd>. It frames the selected bone, or the whole rig if no bone is selected. |

::: tip
With the pointer over the timeline, <kbd>Home</kbd> fits the animation in the timeline instead.
:::

## Undo and redo

Press <kbd>Ctrl</kbd>+<kbd>Z</kbd> to undo and <kbd>Ctrl</kbd>+<kbd>Y</kbd> to redo, or use the **Edit** menu. On macOS, use <kbd>Cmd</kbd> in place of <kbd>Ctrl</kbd>.

Edits made in Pose mode are not part of the undo history.

Press <kbd>Esc</kbd> to cancel what you are doing: it closes an open menu or window, or clears the selection.

## Autosave and recent files

In the desktop app, Keyternity saves a backup of your rig as you work. The backup is a single file named `autosave.skf` in the config folder (**Help > Config Folder**). It is listed with your recent files on the startup window, marked **Auto-generated backup file**.

- To recover your work, open `autosave.skf` from the startup window, then save it. Keyternity asks where to save it, so the backup does not become your working file.
- To change how often the backup can be written, set **Autosave frequency (seconds)** in **Settings > Miscellaneous**.

::: warning
There is one autosave file, and it always holds the rig you edited most recently. It is a safety net, not a replacement for saving.
:::

The recent files list fills in as you open and save rigs. Files that no longer exist are dropped from it. To empty the list, click **Clear recent files** in **Settings > Miscellaneous**.

If you close the app with unsaved changes, Keyternity asks before discarding them. If the app crashed the last time it ran, it offers to open the crash log when it next starts.
