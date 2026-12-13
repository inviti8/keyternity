# Shapes and the face rig

A shape is a sculpted version of a mesh that you blend in by weight: a smile, a blink, a raised brow. The face rig is a set of 13 controls that drive a standard set of face shapes, so you pose a face by dragging handles instead of moving sliders.

## Shapes

A shape (also called a morph target) stores how far each vertex of a mesh moves from where it normally sits. Each shape has a weight from 0 to 1. At 0 the shape does nothing, at 1 it shows in full, and several shapes can be blended at once.

Shapes are applied before the bones deform the mesh, so a sculpted mouth still follows the head when it turns.

Shapes live on a mesh. Select a bone that has a mesh, and the **Shapes** section appears in the **Bone** panel, below **Mesh Deformation**. If the bone has no mesh yet, see [Meshes](/rigging/meshes).

### Add and sculpt a shape

1. Select the bone with the mesh.
2. In the **Shapes** section, click **+ Add Shape**. An empty shape named "Shape" is added.
3. Click **Sculpt** on the shape's row. The shape is shown at full weight and every other shape at 0. Vertex editing turns on so you can see the vertices.
4. Drag vertices to where they should be when the shape is fully on. Your drags change the shape, not the mesh itself.
5. Click **Done** (or **Sculpt** again) when you finish.

To rename a shape, double-click its name. Right-click the name for **Duplicate**, **Mirror to Other Side** and **Delete Shape**.

### The soft brush

While sculpting, **Soft radius** sets how far a drag reaches. Vertices that are not selected but lie within this distance of the ones you drag follow along, fading to nothing at the edge of the radius. This makes a lip or a brow bend smoothly instead of forming a spike.

Set **Soft radius** to 0 to move only the vertices you drag.

### Mirror a shape

To make the other side's version of a shape:

1. Right-click the shape's name.
2. Choose **Mirror to Other Side**.

A flipped copy is made across the mesh's centre line (x = 0 in the mesh's own space). The copy is named for the other side: `Smile_L` makes `Smile_R`, and `Left` becomes `Right`. Other names get "(mirror)" added.

Mirroring matches each vertex with the one nearest its mirror image, so it works best on a mesh that is roughly symmetrical about its centre.

### Capture a shape from a pose

If you already have a look you like made with bones, such as a jaw dragged open, you can turn it into a shape.

1. Pose the bones so the mesh looks the way you want.
2. Select the mesh's bone and click **Capture Pose**.

A new shape named "Pose" is added. At full weight it reproduces that look with no bones moved.

### Key shape weights

Shape weights are animated like anything else. See [Keyframes](/animation/keyframes) for the basics.

1. Select an animation and a frame on the timeline.
2. Drag a shape's weight slider. The change is keyed on that frame.

While a frame is selected, each shape row also shows a diamond. A hollow diamond (◇) means no key on this frame; click it to key the current weight. A filled diamond (◆) means the weight is already keyed here.

If no frame is selected, the panel shows **Select a frame to key weights.** and the slider changes the shape's weight in the setup pose instead. The same happens when the bone is locked.

Shape keys appear on the timeline in the **Shapes** group and work with [layers](/animation/timeline-and-layers).

## The standard face shapes

Keyternity has a standard set of face shapes with fixed names. The face rig and lip sync look for these names, so using them means the rest works without setup.

To add them to a mesh, use the buttons in the **Shapes** section:

- **+ Standard Shapes** adds every standard shape the mesh does not have yet. They are empty, named and ready to sculpt.
- **+ Visemes** adds the standard shapes plus ten mouth shapes for speech: `AI`, `E`, `O`, `U`, `etc`, `WQ`, `MBP`, `L`, `FV` and `rest`.

The standard shapes are:

| Area | Shapes |
| --- | --- |
| Eyes | `Blink_L`, `Blink_R` |
| Brows | `BrowsUp`, `BrowsDown`, `BrowsIn`, `BrowsOuterLower` (each `_L` and `_R`) |
| Nose | `NoseScrunch_L`, `NoseScrunch_R` |
| Mouth | `MouthOpen`, `MouthUp`, `MouthDown`, and `MidMouth`, `MouthNarrow`, `MouthWhistle`, `Smile`, `Frown` (each `_L` and `_R`) |
| Lips | `UpperLipUp_L`, `UpperLipUp_R`, `UpperLipIn`, `UpperLipOut`, `LowerLipDown_L`, `LowerLipDown_R`, `LowerLipIn`, `LowerLipOut` |
| Jaw | `JawSide_L`, `JawSide_R`, `JawTwist_L`, `JawTwist_R`, `JawForward`, `JawBackward` |
| Tongue | `TongueUp` |

`_L` and `_R` mean the character's left and right. Names are matched loosely: `Blink_Left`, `blink_l` and `BlinkL` all count as `Blink_L`. Shapes named in Mixamo's or FaceBot's spelling also count as present.

You do not have to sculpt all of them. A control whose shapes are missing or empty simply does nothing.

## Set Up Face

**Set Up Face** adds a face rig over a mesh: 13 controls for the brows, eyes, nose, mouth, mouth corners, lips, jaw and tongue. Each direction a control moves is connected to the mesh's matching standard shapes.

1. Select the face mesh's bone.
2. Add the standard shapes (**+ Standard Shapes**) and sculpt the ones you need, or generate them (see [Generated faces](#generated-faces)).
3. In the **Shapes** section, click **Set Up Face**.

The Face Rig panel opens. A bone named "Face" is added to the armature to hold the rig. Its controls are not listed in the **Armature** panel; you work them from the Face Rig panel.

You can set up the rig before the shapes exist. When you add, rename or generate standard shapes later, the rig's empty directions are connected to them automatically.

Once a mesh has a rig, the **Set Up Face** button is replaced by **Face Rig Panel**.

## The Face Rig panel

To open it, choose **View › Face Rig Panel**, or click **Face Rig Panel** in the mesh's **Shapes** section. If the rig has more than one face, pick which one from the list at the top of the panel.

The panel shows a mask with coloured controls. The face on the mask moves with the controls, as a preview. Hover over a control to see its name, the box it can travel in, and which kinds of drag it responds to.

| Drag | What it does |
| --- | --- |
| Left-drag | Moves the control. |
| Right-drag | Twists the control (brows and jaw). |
| Middle-drag | Closes the eyes, or pushes the lips and jaw in and out. |

On a trackpad, hold <kbd>Shift</kbd> while dragging for a right-drag and <kbd>Alt</kbd> for a middle-drag.

What each control does with the standard shapes:

| Control | Drag | Result |
| --- | --- | --- |
| `Brow_L`, `Brow_R` | Up and down | Raises and lowers the brow. |
| | Twist | Pulls the brow inward, or lowers its outer end. |
| `Eye_L`, `Eye_R` | Drag down | Closes the eye (blink). The eyes do not move, so any drag works. |
| `Nose_L`, `Nose_R` | Up | Scrunches the nose. |
| `Mouth` | Up, down, left, right | Shifts the whole mouth. It carries the corners, lips and jaw with it. |
| `Corner_L`, `Corner_R` | Up and down | Smile and frown. |
| | Inward | Narrows the mouth. |
| `UpperLip` | Up | Raises the upper lip. |
| | Middle-drag | Pushes the lip out or in. |
| `Jaw` | Down | Opens the mouth. It carries the lower lip. |
| | Left and right | Slides the jaw sideways. |
| | Twist | Twists the jaw. |
| | Middle-drag | Moves the jaw forward or back. |
| `LowerLip` | Down | Lowers the lower lip. |
| | Middle-drag | Pushes the lip out or in. |
| `Tongue` | Up | Raises the tongue. |

The character's left side is on the right of the mask, as if the character faces you.

A control drawn dimmed is not connected to any shape yet, so dragging it changes nothing on the face.

### Key and Reset

Click a control to select it. Its name appears above the mask and it gets an outline.

- **Key** keys the selected control at the current frame. It needs a selected control and a selected frame in an animation.
- **Reset** puts the selected control back at rest. While animating, the reset is keyed.

While you are animating with a frame selected, dragging a control keys it on that frame, just like moving a bone. A small white diamond marks each control that has a key on the current frame.

::: warning
With no animation frame selected, dragging a control changes the rig's setup pose, which affects every frame. Select a frame first when you mean to animate.
:::

Face controls are keyed and layered like bones, so you can keep a blink on one [layer](/animation/timeline-and-layers) and speech on another. When you export, the rig's motion is baked into shape weight keys and the rig itself is left out. See [Exporting](/export/export).

## Generated faces

Instead of sculpting every standard shape by hand, you can mark a few points on the face mesh and let Keyternity build the shapes: mouths, lips, jaw, blinks and brows. Treat the result as a starting point and refine it with **Sculpt**.

The mesh needs vertices where the features are. In particular, the mouth must be able to open: the middle of the upper lip and the middle of the lower lip need to be separate vertices on the mesh's edge. If they are not, cut the mouth line with the Pen tool first (see [Meshes](/rigging/meshes)).

### Mark the landmarks

1. Select the face mesh's bone.
2. In the **Shapes** section, open **Face Landmarks** with the arrow at the right of its heading.
3. Choose the **View** that matches how the face is drawn: **Front**, **¾** or **Profile**.
4. Click **Pick** next to the first landmark, then click the matching vertex on the mesh. Vertex editing turns on by itself. The next landmark is picked automatically, so you can keep clicking down the list.

Landmarks are listed in the order to map them: the midline first (`UpperLipMid`, `LowerLipMid`, `NoseTip`, `Chin`), then one side of the face, the character's left: the mouth corner and lip points, the eye corners and lids, the brow, and the nose wing.

In the list, a filled green dot means the landmark is mapped. Click **✕** on a row to clear that landmark, or **Clear All** to start over. Mapped landmarks are also drawn over the mesh while the section is open.

### The three views

- **Front**: map the midline and one side. The other side is mirrored across the midline.
- **¾** (three-quarter): the far side is worked out from a turned-head model. Map one far-side point first, such as the far mouth corner, so Keyternity can tell how far the head is turned.
- **Profile**: map only the visible side. Paired shapes act on that side alone, and **Derive Other Side** is not available.

### Derive the other side

For **Front** and **¾** views:

1. Click **Derive Other Side**. Keyternity suggests the other side's landmarks, snapped to vertices. Suggestions show as hollow amber circles.
2. Check each suggestion. Click **✓** to confirm one, or **Pick** to choose a different vertex.

### Generate the face

1. Choose a **Style** for how far the shapes move: **Subtle**, **Standard** or **Cartoon**.
2. Tick **With visemes** if you also want the ten viseme mouth shapes (useful for [lip sync](/animation/audio-and-lip-sync)).
3. Click **Generate Face**.

Keyternity creates any standard shapes the mesh lacks and fills in every shape it can from the landmarks.

**Generate Face** stays disabled until the mouth corners, or the nose tip and chin, are mapped, because shapes are measured in mouth widths and nose-to-chin lengths. Warnings in the section tell you what is missing, including a missing lip seam.

You can generate again after moving landmarks or changing the style. Regenerating keeps the corrections you sculpted on top of generated shapes.

After generating, click **Set Up Face** to add the rig, then pose the face in the Face Rig panel.
