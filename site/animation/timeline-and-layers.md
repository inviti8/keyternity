# Timeline and layers

The timeline shows every key of the selected animation, one row per bone and property. This page covers moving around it, selecting and retiming keys, and using animation layers to keep separate kinds of motion apart.

For setting keys in the first place, see [Keyframes](/animation/keyframes).

## Parts of the timeline

![The timeline](/img/timeline.png)

From top to bottom:

- The **ruler**, which counts frames or seconds and shows the current frame.
- The **layer stack**, once the animation has layers.
- Audio clips, if the animation has any. See [Audio and lip sync](/animation/audio-and-lip-sync).
- The **rows** of keys, with their labels on the left.
- The **range bar**, for scrolling and zooming in time.
- The **bottom bar**, with playback, frame, frame rate and keying controls.

## Navigate in time

### The current frame

- Press or drag on the ruler to scrub.
- Click empty space in the rows to go to that frame.
- Type a number in **Frame:** in the bottom bar.

### The range bar

The bar under the rows stands for the whole animation. The lighter handle on it is the part you can see.

- Drag the middle of the handle to scroll.
- Drag either end of the handle to zoom. The other end stays where it is.
- Click the bar outside the handle to jump there.
- Double-click the bar to fit the whole animation.

The bar also marks the last frame of the animation and the current frame.

### Zooming and panning

| Action | How |
|---|---|
| Zoom around the pointer | Hold <kbd>Ctrl</kbd> and scroll over the timeline, or scroll over the ruler or the range bar |
| Zoom around the current frame | The **+** and **-** buttons in the bottom bar |
| Pan in time | Drag with the middle mouse button |
| Scroll the rows up and down | Scroll over the rows |
| Fit the whole animation | <kbd>Home</kbd> with the pointer over the timeline |
| Fit the selected keys | <kbd>Shift</kbd>+<kbd>Home</kbd> with the pointer over the timeline. With nothing selected, it fits all keys. |

While an animation plays, the view follows the playhead.

### Frames or seconds

The **f** button in the bottom bar switches the ruler between frames and seconds. It reads **s** while the ruler counts seconds.

### The End frame

**End:** in the bottom bar is the animation's last frame.

- Until you set it, it follows the last key and its label is dimmed.
- Type a frame to set it. Playback then loops there, exports stop there, and frames after it are dimmed. A line marks the End in the rows.
- An End after the last key holds the final pose until the loop restarts.
- Keys after the End are kept, but not played.
- Click the **⟲** button next to the field to follow the last key again.

## Rows

Rows appear for bones that have keys.

- **Summary**, at the top, shows a mark on every frame where anything is keyed.
- Each **bone** has a header row that shows a mark wherever any of its properties has a key.
- Under a bone, each keyed property has a row: **Position**, **Rotation**, **Scale**, **Tint**, **Texture**, **Visibility**, **Z-index**, **IK** and **Shapes**. Each kind has its own colour.

To see more or less detail:

- Click the arrow next to a bone to fold or unfold its property rows. A folded bone still shows its marks, so you can compare the timing of many bones at once.
- Click the arrow on the **Summary** row to fold or unfold every bone.
- A property with several channels has an arrow at the right end of its label. Click it to show the channels separately, such as **Position X** and **Position Y**, or one row per shape.
- Click a bone's name to select that bone.
- Drag the right edge of the label column to make it wider or narrower.

Diamond marks are keys that blend from the previous key. Square marks are keys that switch on their frame: texture, visibility, Z-index and IK settings, and any key whose easing is **Snap**.

Hover over a mark on the **Summary** row or a bone's header row to see what is keyed on that frame.

## Select keys

| To select | Do this |
|---|---|
| One mark | Click it |
| More marks | <kbd>Ctrl</kbd>-click or <kbd>Shift</kbd>-click them. <kbd>Ctrl</kbd>-click a selected mark to deselect it. |
| A rectangle of keys | Drag from empty space in the rows. Hold <kbd>Ctrl</kbd> or <kbd>Shift</kbd> to add to the selection. |
| Every key of a bone on one frame | Double-click one of the bone's keys on that frame, or click the mark on the bone's header row |
| Every key on one frame | Click the mark on the **Summary** row, or <kbd>Alt</kbd>-click the frame on the ruler |
| Every key in a row | Right-click the row's label and choose **Select Row's Keys** |

Selected keys are green. Clicking empty space clears the selection.

A mark on a property row stands for all of that property's channels on the frame. Clicking the **Position** mark selects both the X and the Y key.

## Move and delete keys

- **Move:** drag a selected mark left or right. All selected keys move by the same number of frames. A moved key that lands on another key of the same channel replaces it.
- **Delete:** right-click a selected key and choose **Delete Keyframe(s)**. You can also drag the keys up out of the rows. The preview turns red, and releasing deletes them.
- **Delete a whole row:** right-click the row's label and choose **Delete Row's Keys**.

Keys cannot move before frame 0.

## Scale keys in time

Scaling a selection makes a motion faster or slower without moving each key by hand. Keys are scaled around the current frame: keys on it stay put, and the others move toward it or away from it.

### By dragging

1. Select the keys.
2. Put the current frame where the scaling should pivot.
3. With the pointer over the timeline, press <kbd>S</kbd>. Or right-click a selected key and choose **Scale Keys (S)**.
4. Move the pointer left or right. A readout next to the pointer shows the factor and the old and new length in frames, and the keys preview where they will land.
5. Click or press <kbd>Enter</kbd> to apply. Right-click or press <kbd>Esc</kbd> to cancel.

Hold <kbd>Ctrl</kbd> to snap the factor to steps of 0.25.

You can also hold <kbd>Alt</kbd> and drag a selected key. Releasing the mouse applies the scale.

### By typing

1. Select the keys and set the current frame.
2. Right-click a selected key and choose **Scale Keys…**.
3. Enter a **Factor**, or a **New length** in frames.
4. Click **Apply**.

### Rules

- New positions are rounded to whole frames.
- A negative factor reverses the keys. When dragging, this happens when you move past the pivot.
- No key can go before frame 0. The factor stops at the value that would put a key there.
- When two keys of one channel land on the same frame, they merge. The key that moved farther is kept, so the extremes of the motion survive. The readout shows how many keys will merge.
- Easing is kept. Only the timing changes.

## Animation layers

![The timeline with a layer added](/img/layers.png)

Layers keep separate kinds of motion in separate places inside one animation. For example, a breathing cycle over a walk, or a facial expression over lip sync. Layers combine as the animation plays.

Every animation has a bottom layer called **Base**. An animation without extra layers shows no layer stack.

### Add a layer

Click **+ Layer** above the row labels. Once the animation has layers, the button is a small **+** at the right of the layer header.

The new layer goes on top, is Additive, and becomes the layer you are editing.

The header reads **Layers**, with the number of layers and the name of the layer being edited. Click it to fold or unfold the stack.

### Choose the layer to edit

Click a layer's name. One layer is edited at a time:

- New keys go to that layer, whether they come from moving a bone, the bone panel, **Set Key** or pasting.
- The rows show that layer's keys as marks. Keys on the other playing layers show as faint ticks on the same rows.
- Each layer's row in the stack shows a tick on every frame it has keys.

When you pose a bone on an upper layer, Keyternity works out the key that layer needs so that the combined result matches what you set on the canvas.

### Override and Additive

Each layer above Base has a mode button. Click it to switch.

- **+** is **Additive**. The layer adds its offset from the rest pose to what is below it. For scale, it multiplies. Use it for motion that goes on top, such as breathing or a head tilt.
- **=** is **Override**. The layer replaces what is below it, by its weight.

A layer only affects the bones and properties it has keys for. Everything else passes through from the layers below.

Properties that switch instead of blending (texture, visibility, Z-index, IK bend and Copy Target Rotation) always behave as Override. The top layer with a key wins, as long as its weight is 50% or more.

On an Additive layer, the first key you set on a property also adds a key on frame 0 with the rest pose value, which is an offset of zero. An Override layer does not get this automatic key, so it does not hold the rest pose over the layers below.

### Weight, mute, solo and lock

Each layer above Base has these controls on its row:

| Control | What it does |
|---|---|
| Percentage | **Weight**: how much the layer applies, from 0% to 100%. Drag left or right to change it. Double-click for 100%. |
| **M** | **Mute**: the layer does not play. |
| **S** | **Solo**: only soloed layers play, together with Base. |
| **L** | **Lock**: the layer cannot be edited. |
| **⚙** | Opens the layer's play mode, link and generators. |

Base has none of these controls. It always plays at full weight.

### Rename, reorder, duplicate, delete

Double-click a layer's name to rename it. Right-click a layer for its menu:

- **Rename**
- **Play & Generators…**
- **Move Up** and **Move Down**
- **Duplicate Layer**
- **Merge Down**: bakes the layer into the one below it, which then plays as the two did together.
- **Delete Layer**
- **Flatten All Layers**: bakes every playing layer into Base and removes the layers.

**Merge Down** only works when the layer below is Base or a plain layer. It does nothing when the layer below is Looped, linked, or has generators. Merge into Base or flatten instead.

Merging and flattening work frame by frame, so the result plays the same as before. Runs of frames on a straight line are reduced to two keys.

## Looped layers

A layer normally follows the animation frame for frame. A Looped layer has its own length and repeats for as long as the animation runs, without being stretched. A three second breathing loop then works under a short jump and a long idle alike.

To make a layer loop:

1. Click **⚙** on the layer, or right-click it and choose **Play & Generators…**.
2. Next to **Play:**, choose **Looped**.
3. Set the options:
   - **Length**: how long one loop is, in seconds.
   - **Speed**: a multiplier for how fast the loop plays.
   - **Phase**: start this far into the loop, so two characters do not breathe in step.
   - **Free-running**: while playing in the editor, the loop keeps its own clock whatever the animation does, as it would in a game.
4. Click **Close Loop** to copy each channel's first key to the end of the loop, so it repeats without a pop.

Tick **Ping-pong** to play the loop forward then backward, so a movement and its return need only be keyed once. A full cycle is then twice the length. To loop keys you have already made, select them, right-click and choose **Loop Keys** (see [Motion paths](/animation/motion-paths#looping-a-few-keys)).

While you edit a Looped layer, the timeline shows the loop in its own time. Its keys start at frame 0, amber lines mark where it repeats, and the repeats are drawn faintly. Keying on any frame writes the key at the matching frame of the loop, so every repeat shows the change. The layer's name in the stack is followed by **⟲**.

::: warning
If the animation's length is not a whole number of loops, the settings window warns that the loop will jump where the animation restarts once it is exported. Change the loop **Length**, or the animation's **End**, so they fit.
:::

Free-running only affects playback in the editor. Scrubbing and all exports use the animation's own time, so renders are repeatable.

## Linked layers

A layer can play another animation instead of holding its own keys. Make a "Breathing" animation once, link it into your walk, idle and talk animations, and editing it updates all three.

1. Open the layer's settings with **⚙**.
2. Next to **Link:**, choose the animation to play. Choose **None** to remove the link.

Things to know:

- A linked layer plays the linked animation's Base keys and Base generators, at that animation's frame rate.
- You cannot key a linked layer in place. Edit the animation it links.
- An animation cannot link itself.
- With **Play:** set to **Linear**, the linked animation plays once from the start. Set it to **Looped** to repeat it.
- The layer's name in the stack is followed by an arrow and the linked animation's name.

## Generators

A generator produces motion from a wave instead of keys. It drives one property of one bone, and its value is added to the layer's keys, or to the rest pose value when that property has no keys. Use generators for breathing, bobbing or idle sway.

### Add a generator

From a row in the timeline:

1. Right-click the label of a **Position**, **Rotation**, **Scale** or **Tint** row.
2. Choose **Add Wave Generator**.

The generator is added to the layer you are editing. If you are editing Base, a new Additive layer named **Procedural** is created for it. On a property row with several channels, the generator goes on Position X, Scale W or Alpha Tint. Open the row and right-click a channel to pick another.

From the layer settings:

1. Select a bone.
2. Open the layer's settings with **⚙**.
3. Next to **Add to** and the bone's name, click **Rotation**, **Position X**, **Position Y**, **Scale W** or **Scale H**.

A layer with generators shows **~** after its name.

### Generator settings

Each generator is listed under **Generators** in the layer settings:

- **Wave**: **Sine**, **Triangle**, **Square** or **Noise**.
- **Amplitude**: how far the value swings.
- **Period**: seconds per cycle. For noise, seconds per bump.
- **Phase**: shifts the wave in time, in seconds.
- **Offset**: a constant amount added to the wave.
- **Octaves** and **Seed**, for **Noise** only: the amount of detail, and which random pattern is used.

On a Looped layer, the period snaps to a whole fraction of the loop length and noise repeats over the loop, so the result always loops.

Click **✕** on a generator to remove it.

### Bake a generator

Click **Bake** on a generator to turn it into keys that you can edit by hand. Keys are placed every 2 frames, over the loop for a Looped layer or over the whole animation otherwise. The generator is removed.

## Lip sync layers

Generated lip sync is written to its own locked layer, so regenerating it never touches your other layers. See [Audio and lip sync](/animation/audio-and-lip-sync).

## Layers and exporting

Layers are an editing tool. Saving your project keeps them, with their play modes, links and generators. Exports bake them into one:

- Exporting the armature for a game runtime, and exporting to DragonBones, flatten every playing layer into a single set of keys. Loops, links and generators are baked frame by frame. See [Exporting](/export/export) and [DragonBones](/export/dragonbones).
- Frame sequences, spritesheets and video are rendered from the combined pose. See [Frame sequences](/animation/frame-sequences).

Muted layers are left out, and solo is respected, just as during playback. A baked loop restarts when its animation restarts.
