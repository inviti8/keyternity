# Photoshop import

Keyternity can build a rig from a layered Photoshop (`.psd`) file. Every visible layer becomes its own bone and texture, and groups become the parent bones that hold the hierarchy.

Any program that saves `.psd` files with layers and groups will do.

## Import a PSD

Do any of these:

- On the startup window, click **Import** and pick the `.psd`.
- Choose **File > Open** (<kbd>Ctrl</kbd>+<kbd>O</kbd>) and pick the `.psd`.
- Drag the `.psd` onto the Keyternity window.

Keyternity then tells you that the textures have been imported and asks **Replace armature as well?**

- Click **Yes** to build the bones from the PSD. For a first import, this is what you want.
- Click **No** to bring in only the textures and keep the bones you have. See [Re-import a PSD](#re-import-a-psd).

## What you get

### Layers

- Each visible layer becomes a bone with a texture. Both are named after the layer.
- Each texture is trimmed to the layer's art, so transparent space around it is not kept.
- Each bone sits at the center of its art, so the rig looks the same as the PSD.
- Layers are stacked as in Photoshop: a layer higher in the layers panel gets a higher z-index and is drawn in front.
- Layers outside any group are imported too.
- Hidden layers are skipped, and so is everything inside a hidden group. Empty layers are skipped.
- If two layers have the same name, the second texture is named with a number, for example `arm 2`.

### Groups

- Each visible group becomes a bone without a texture, named after the group. The layers and groups inside it become its children.
- A group inside another group becomes a child of that group's bone.
- A group bone sits at the center of the art inside it, unless you give it a [`$pivot` layer](#set-a-group-s-pivot).
- When a group contains exactly one other group, its bone is aimed at that child group's bone and given a length that reaches it. An arm built as `upper arm` > `lower arm` > `hand` comes in as a chain of bones pointing down the limb.

### The Root bone

A bone named **Root** is created at the center of the canvas. Top-level groups and layers are its children.

Group bones and Root are folded in the **Armature** panel after import. Click the arrow beside one to see what is inside.

### Textures and styles

The textures are added to a style named **Default**, which is created if the rig does not have one. See [Textures and styles](/rigging/textures-and-styles).

## Marker layers

A layer whose name contains `$` is a marker. Markers are never imported as art; they tell Keyternity how to build the rig. Only the marker's name and position matter, so it can hold a dot or any small mark.

### Set a group's pivot

By default a group's bone sits at the center of the group's art. To choose the joint yourself:

1. Inside the group, add a layer named `$pivot`.
2. Draw a small mark on it where the group should rotate, for example at the shoulder for an arm group.

The group's bone is placed at the center of that mark.

### Set up inverse kinematics

Marker layers can also set up an IK chain, so a limb arrives ready to pose by its target.

1. In each group that belongs to the limb, add a layer named `$ik_` followed by a number, for example `$ik_1`. Use the same number for every group in the same chain, and a different number for each limb.
2. To force the direction the limb bends, add a layer named `$ik_clockwise` or `$ik_counterclockwise` to one of the chain's groups.

A chain needs at least two groups. On import, the last group in the chain gets the IK constraint, which turns the groups above it, and a target bone named after it (for example `hand Target`) is created where that group is drawn. Nothing moves when the IK is added.

See [Inverse kinematics](/rigging/ik) for how to work with the result.

## Style variants

You can draw alternative art for a part, such as a second outfit, in the same PSD.

1. Inside the group that holds the original layer, add a group whose name contains `$` followed by the style's name in double quotes, for example `$"Winter"`.
2. Inside that group, add layers with the same names as the layers they replace.

On import, each of those layers becomes a texture in the named style, with the same texture name as the original. No bones are created for the style group. Switch the style on to swap the art. See [How styles work](/rigging/textures-and-styles#how-styles-work).

## Re-import a PSD

When you change the art in Photoshop, import the PSD again into the open rig to update its textures.

1. Open your rig.
2. Choose **File > Open** and pick the updated `.psd`, or drag it onto the window.
3. When asked **Replace armature as well?**, click **No**.

The textures from the PSD replace the textures of the same name in the rig's styles. Your bones, meshes and animations stay as they are.

::: warning
Clicking **Yes** replaces every bone in the rig with a fresh set built from the PSD. Do this only when you want to start the rig again from the art.
:::

::: tip
Textures are matched by name, so keep layer names the same between versions of the PSD. A layer with a new name comes in as a new texture, which you can then assign to a bone.
:::

## Tips for preparing the file

- Put each part that should move on its own layer.
- Group the parts of a limb inside each other in the order they hang: the hand's group inside the lower arm's group, inside the upper arm's group.
- Hide reference and sketch layers before saving, so they are not imported.
- Layers that extend past the canvas edge are imported safely.

After importing, continue with [Bones](/rigging/bones) to adjust the skeleton, and [Meshes](/rigging/meshes) and [Skinning](/rigging/skinning) to make parts bend.
