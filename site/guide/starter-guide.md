# Starter guide

This walkthrough takes you from an empty window to a small animated rig: open a sample, bring in your own art, add bones, key a simple motion, save and export. Each step links to the page that covers it in detail.

## 1. Start the app

When Keyternity opens you see the startup window. On the left are **New**, **Import** and **Samples**. In the middle are the files you opened recently. On the right are links to this documentation, **Check for Update** and the **Language** list.

If you have not installed the app yet, see [Install](/guide/install).

## 2. Look at a sample first

![The Samples list on the startup window](/img/samples-list.png)

A finished rig is the quickest way to see how the pieces fit together.

1. Click **Samples**.
2. Pick one:
   - **Skellington**: a character with rubberhose-style limbs that uses mesh deformation.
   - **Skellina**: a character with simple two-bone limbs and no meshes.
   - **Alice**: a full-body character rigged from a single drawing, with an idle animation.
   - **Pig**: a four-legged animal with idle and look-up animations.
3. Click bones in the **Armature** panel and watch the **Bone** panel change.
4. Click **Animation** in the mode tabs, select an animation and press <kbd>Space</kbd> to play it.

When you want to return to the startup window, choose **File > Startup**.

::: tip
The mode tabs, panels and canvas tools are described in [The interface](/guide/interface).
:::

## 3. Start your own rig

You have two ways to begin.

**From layered art.** If your character is a Photoshop file with one layer per body part, click **Import** on the startup window and pick the `.psd`. Every visible layer becomes a bone with its own texture, and groups become parent bones. See [Photoshop import](/rigging/psd-import).

**From scratch.** Click **New** to get an empty rig, then bring in images yourself:

1. In the **Armature** panel, open the **👕 Styles** dropdown and choose **[Setup]**.
2. In the Styles window, click **New** next to **Styles** and name the style.
3. With the style selected, open **New** next to **Textures** and choose **Import**. Pick one or more images.

See [Textures and styles](/rigging/textures-and-styles) for the rest of the Styles window.

## 4. Add bones

![The canvas toolbar](/img/toolbar.png)

*Extrude is the fourth button, after Move, Rotate and Scale.*

Bones are the parts you move. A bone can show a texture, or it can be an invisible joint that other bones hang from.

To build a chain of bones with **Extrude**:

1. Press <kbd>B</kbd>, or click the **Extrude** button in the toolbar above the canvas. With nothing selected, the new bone appears in the middle of the view.
2. Drag the bone to where the joint should be, for example the hips.
3. Press <kbd>B</kbd> again. A child bone appears just off the first one, already selected. Drag it into place.
4. Repeat to continue the chain.

You can also click **New Bone** in the **Armature** panel, and drag bones onto each other in the list to change which bone is the parent. See [Bones](/rigging/bones).

## 5. Attach textures

1. Select a bone.
2. In the **Bone** panel, open the **Texture:** dropdown under **Texture & Visuals** and pick a texture.
3. Move, rotate and scale the bone with the gizmo on the canvas until the art sits where you want it.

If two pieces of art overlap the wrong way round, change the bone's **Z-Index:**. Higher numbers draw in front.

For limbs that should bend smoothly instead of turning as stiff pieces, turn the texture into a mesh and bind it to the skeleton. See [Meshes](/rigging/meshes) and [Skinning](/rigging/skinning).

## 6. Test the rig

Click **Pose** in the mode tabs. In Pose mode you can move bones freely to see how the rig behaves, and nothing you do changes the rest pose. Click **Armature** to put every bone back.

## 7. Key a simple motion

1. Click **Animation** in the mode tabs (or press <kbd>A</kbd>). The timeline opens.
2. In the **Animation** list, click **New** and type a name.
3. Select the animation, then click a frame in the timeline, for example frame 0.
4. Select a bone and click **◆ Set Key** (<kbd>I</kbd>) to hold its current pose on that frame.
5. Click a later frame and rotate or move the bone. Editing a bone while animating keys it automatically.
6. Press <kbd>Space</kbd> to play.

Keyframes, easing and the timeline are covered in [Keyframes](/animation/keyframes) and [Timeline and layers](/animation/timeline-and-layers).

## 8. Save

Choose **File > Save** (<kbd>Ctrl</kbd>+<kbd>S</kbd>). The rig is saved as a `.skf` file, with its textures and animations inside it. The file then appears in the recent files list on the startup window.

Keyternity also keeps an automatic backup as you work. See [Autosave and recent files](/guide/interface#autosave-and-recent-files).

## 9. Export

Choose **File > Export** (<kbd>Ctrl</kbd>+<kbd>E</kbd>) and pick what you need from the tabs on the left of the Export window: **Armature**, **Spritesheet**, **Frame Sequence**, **Video** or **DragonBones**.

::: tip
The image and video exports need at least one animation. To export just the rest pose, create an empty animation first.
:::

See [Exporting](/export/export) and [DragonBones](/export/dragonbones).

## Where to go next

- [Bones](/rigging/bones): the hierarchy, the gizmo, bone length and pivots.
- [Inverse kinematics](/rigging/ik): pose an arm or a leg by moving one target.
- [Physics](/rigging/physics): sway for tails, hair and clothes.
- [Shapes and the face rig](/animation/shapes-and-face-rig) and [Audio and lip sync](/animation/audio-and-lip-sync): faces and dialog.
- [Settings and shortcuts](/more/settings-and-shortcuts): every default key.
