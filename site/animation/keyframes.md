# Keyframes

In Animation mode you pose the rig on different frames, and Keyternity fills in the motion between those poses. This page covers creating animations, setting and deleting keys, easing, copying keys, onion skinning and playback.

## Open Animation mode

![The timeline in Animation mode](/img/timeline.png)

The mode buttons **Armature**, **Pose** and **Animation** sit at the top of the canvas.

- Click **Animation**, or press <kbd>A</kbd>, to open the animation panel along the bottom of the window.
- Click **Armature**, or press <kbd>A</kbd> again, to go back to editing the rest pose.

The left side of the panel is the list of animations. The rest is the timeline, which is described in [Timeline and layers](/animation/timeline-and-layers).

## Create and manage animations

To create an animation:

1. Click **New** above the animation list.
2. Type a name and press <kbd>Enter</kbd>.
3. Click the animation in the list to select it. Its timeline appears.

Other things you can do in the list:

- **Rename:** click the selected animation again, or right-click it and choose **Rename**.
- **Duplicate** or **Delete:** right-click the animation.
- **Reorder:** drag an animation above or below another.
- **Play:** an animation that has keys shows a small play button on its row, so you can play it without selecting it.

## Key a pose

A key stores one property of one bone on one frame. While an animation is selected, editing a bone keys it automatically:

1. Click a frame on the ruler at the top of the timeline, or type it in **Frame:**.
2. Select a bone and move, rotate or scale it on the canvas, or change a value in the bone panel.
3. Go to another frame and pose the bone again.

Only the property you changed is keyed. Rotating a bone adds a Rotation key and nothing else.

The first time you key a property on a frame other than 0, Keyternity also adds a key on frame 0 holding the rest pose value, so the motion has a starting point.

::: tip
Edits are not recorded while an animation is playing. Pause first, or turn on **Edit while animating** in the settings (see [Settings and shortcuts](/more/settings-and-shortcuts)).
:::

### Set Key, Key All and Delete Key

The bottom bar of the timeline has buttons for keying without moving anything. They act on the current frame.

| Button | Shortcut | What it does |
|---|---|---|
| **◆ Set Key** | <kbd>I</kbd> | Keys the position, rotation and scale of the selected bones as they are shown now. Use it to hold a pose. |
| **◆ Key All** | <kbd>Shift</kbd>+<kbd>I</kbd> | Keys every bone without a texture (the skeleton, and controls such as IK targets). |
| **Delete Key** | <kbd>Alt</kbd>+<kbd>I</kbd> | Removes the selected bones' keys on this frame, or every key on the frame when no bone is selected. |

### Breakdown

A breakdown is a pose between two existing keys.

1. Select the bones.
2. Go to a frame between their previous and next keys.
3. Drag the **Breakdown** slider. 0% is the previous pose, 100% is the next one, and 50% is halfway. The pose updates as you drag.

The slider keys position, rotation and scale. A property with a key on only one side takes that key's value.

### Locked bones

A locked bone is never keyed. Editing it in Animation mode changes the rest pose instead, on every frame. Lock a bone when you want to adjust the rig without recording keys. See [Bones](/rigging/bones).

## What can be keyed

Changing any of these in Animation mode adds a key on the current frame:

- **Position**, **Rotation** and **Scale**, from the canvas or the bone panel.
- **Texture**: swap the bone's texture on a frame. See [Textures and styles](/rigging/textures-and-styles).
- **Tint**: red, green, blue and alpha.
- **Z-Index**: the drawing order.
- **Visible**: show or hide a bone from a frame onward.
- Inverse kinematics: **Weight**, **Bend** and **Copy Target Rotation**. Keying the weight lets you switch between IK and keyed rotation. See [Inverse kinematics](/rigging/ik).
- Shape weights. See [Shapes and the face rig](/animation/shapes-and-face-rig).

Position, rotation, scale, tint, IK weight and shape weights blend smoothly between keys. Texture, visibility, Z-index, IK bend and Copy Target Rotation switch on the frame of the key. In the timeline, blended keys are diamonds and switching keys are squares.

A bone's length is part of the rest pose and is not keyed.

## Easing

Easing controls how the motion arrives at a key from the key before it.

1. Click a key in the timeline, or a frame that has keys. The side panel shows **Keyframe** and the frame number.
2. Choose a **Preset**.

The presets are **Linear**, **Snap**, and an In, Out and In-Out version of each of **Sine**, **Quad**, **Cubic**, **Quart**, **Quint**, **Expo**, **Circ** and **Back**.

- **Linear** moves at a constant speed.
- **In** starts slowly, **Out** ends slowly, and **In-Out** does both. From Sine to Expo the effect gets stronger.
- **Back** overshoots slightly.
- **Snap** does not blend. The previous value holds until this frame, then jumps.

### Custom curves

Below the preset is a curve graph with two handles. Drag a handle to shape your own curve. The preset then reads **Custom**. You can also type the handle positions in the **Start** and **End** fields.

Things to know:

- The preset applies to every key on that frame, for all bones.
- Keys on frame 0 have nothing before them, so there is nothing to edit. Select the next key instead.
- With **Snap**, the graph is disabled. Choose another preset to use it again.

## Copy and paste keys

1. Select the keys in the timeline. See [selecting keys](/animation/timeline-and-layers#select-keys).
2. Right-click one of them and choose **Copy Keyframe(s)**. <kbd>Ctrl</kbd>+<kbd>C</kbd> also copies the selected keys.
3. Right-click the frame where the keys should start, on empty timeline space or on a key, and choose **Paste Keyframes**.

The earliest copied key lands on the frame you clicked, and the others keep their spacing after it. Pasted keys go to the same bones they were copied from. You can paste into another animation.

::: warning
Pasting replaces keys of the same property that are already on the frames it lands on, including those of other bones. Check the frames you paste onto.
:::

To copy a whole animation, right-click it in the list and choose **Duplicate**.

## Onion skinning

Onion skinning draws the neighbouring keyed poses on the canvas, before and after the current frame, so you can judge the spacing between poses.

Click the half-moon button in the bottom bar (its tooltip is **Toggle onion layers**) to turn it on or off. The button is available once the animation has keys.

## Playback and frame rate

- **Play / Pause:** click **Play** in the bottom bar or press <kbd>Space</kbd>. Playback starts at frame 0 and loops at the animation's last frame. See [End frame](/animation/timeline-and-layers#the-end-frame).
- **Step one frame:** <kbd>D</kbd> goes back and <kbd>F</kbd> goes forward. Both wrap around at the ends of the animation.
- **Jump between keys:** <kbd>Shift</kbd>+<kbd>D</kbd> goes to the previous key and <kbd>Shift</kbd>+<kbd>F</kbd> to the next.
- **Scrub:** press or drag on the ruler.

Each animation has its own frame rate, shown in **FPS:** in the bottom bar. New animations start at 60. When you change it, keys are moved so the animation keeps its timing in seconds. If the new rate would put two keys on the same frame, the change is refused and a message suggests spreading the keys out or changing the rate in smaller steps.

All of these shortcuts can be changed. See [Settings and shortcuts](/more/settings-and-shortcuts).
