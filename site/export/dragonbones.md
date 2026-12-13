# DragonBones

Keyternity opens DragonBones rigs and exports its own rigs as DragonBones 5.5 JSON. Both directions are in the desktop app.

A DragonBones rig is three files that share a name:

| File | Contents |
|---|---|
| `<name>_ske.json` | The skeleton: bones, pictures, meshes and animations |
| `<name>_tex.json` | Where each picture sits on the atlas |
| `<name>_tex.png` | The atlas image |

Keep the three together in one folder.

## Importing a DragonBones rig

1. Choose **File › Open**.
2. Pick the rig's `<name>_ske.json`.

Keyternity finds `<name>_tex.json` and its image next to it. Rigs with several atlas pages (`<name>_tex_0.json`, `<name>_tex_1.json`, and so on) are read too. If no atlas is found beside the file, the import stops and says which file it expected.

The rig opens as an ordinary Keyternity rig. Edit it, then save it as a `.skf` with **File › Save**.

Only DragonBones 5.x JSON is supported. For an older file, Keyternity shows a message naming the official converter (`dragonbones-tools`) that upgrades it. The binary `.dbbin` format is not supported.

### What carries over

- **Bones**, with their hierarchy and rest pose.
- **Pictures**: each slot becomes a bone that shows the slot's texture. Atlas regions that were rotated or trimmed are restored.
- **Slots with several pictures**: swapped with texture keys on one bone where the pictures share a placement. Otherwise each picture gets its own bone, named `<slot>/<number>`, shown and hidden by keys.
- **Draw order** and **slot color** (as tint), including their animation.
- **Meshes**. Weighted meshes come in skinned to their bones in bind pose (see [Skinning](/rigging/skinning)).
- **Animations**: move, rotate and scale keys with their easing, picture swaps, color and draw order. Looping animations get a closing key so they loop the same way.

### What is baked

Some DragonBones features have no direct match, so Keyternity works out the pose DragonBones would produce and writes it as a key on every frame:

- **Inverse kinematics.** The bones in IK chains get baked keys. The rig has no IK constraints after import, and the rest pose is shown without IK, so it can look different from DragonBones while every animation frame matches.
- **Bones that do not inherit rotation or translation** from their parent.

Baked bones animate correctly, but they have a key on every frame, which makes them harder to edit by hand.

### What cannot be carried over

After the import, a message headed "Imported from DragonBones. A few things couldn't be carried over exactly:" lists what applies to your rig. It can include:

- **Mesh deform (FFD) animation**. The mesh keeps its shape; the deform keys are dropped.
- **Skew** on bones or pictures. It is dropped.
- **Color offsets** on slots. Only the color multipliers are used.
- **Nested armatures and bounding boxes** in slots. They are skipped.
- **Events and actions** in animations.
- **IK timelines** (IK switched or blended during an animation).
- **Extra skins**. Only the default skin is imported.
- **Extra armatures**. If the file holds several, only the first is imported.
- **Missing textures**: a picture named in the skeleton but absent from the atlas.
- **Meshes bound away from the setup pose**. Their weights are approximated.
- **Atlas scale** other than 1. Textures come in at the atlas's resolution.

Read the list before you close it; it is shown once.

A rotated part under a parent that is squashed or stretched unevenly can also look slightly different, because DragonBones skews such parts and Keyternity does not.

## Exporting to DragonBones

![The DragonBones tab of the Export window](/img/export-dragonbones.png)

1. Choose **File › Export** and open the **DragonBones** tab.
2. Set **Atlas padding**, the space between textures on the atlas.
3. Click **Export**, choose a folder and type a name.

Keyternity writes `<name>_ske.json`, `<name>_tex.json` and `<name>_tex.png` into that folder. You can type just the name; a `_ske.json` ending is not needed.

### What is covered

- Bones, their rest pose and hierarchy.
- Textures, as pictures or meshes, with draw order, tint and hiding.
- Meshes and their weights.
- Animations: move, rotate and scale keys with their easing, texture swaps, tint, draw order and hiding.

Keys are kept as keys with their curves where DragonBones can express them. Where it cannot, that track is written as a key on every frame. This happens, for example, when the X and Y of a move or scale have keys on different frames or with different easing.

### What changes on the way out

- **IK is baked into rotations.** Bones moved by IK get a rotation key on every frame, and the rest pose uses the IK result. The exported rig has no IK constraints.
- **Layers are flattened.** Each animation's layers are combined into one, because DragonBones plays one track per animation.
- **Shapes are baked into FFD keys.** Shape animation, including lip sync and face rig poses, becomes DragonBones mesh deform keys. Face rig control bones are removed.
- **Bind-posed meshes become native skinning.** Meshes skinned in bind pose are written as ordinary DragonBones weighted meshes, and their helper bones are not exported.
- **Only the active style is exported**, as one atlas. If several styles are active, they are merged the way the canvas shows them. If the textures do not fit on one atlas, the export stops with a message; turn off styles you do not need.
- **Physics is not exported.**
- **Audio is not exported.**
- **One frame rate.** DragonBones has one frame rate per rig. Keyternity uses the highest FPS among your animations and moves the keys of slower animations to match, rounded to whole frames.
- **Bone names are made unique.** DragonBones finds bones by name, so duplicates become `name_2`, `name_3`, and so on.
- **Helper bones may appear.** Meshes bound along a path, and textures with a pivot under an unevenly scaled bone, get helper bones named `<bone>__path<number>` or `<bone>__pivot`, keyed on every frame.
- **Animations loop.** Each animation is written to loop, and ends at its end frame.

::: warning
The DragonBones files are for playback. Keep your `.skf` as the working file. Importing your own export brings back the bones, meshes and motion, but not IK constraints, layers, shapes or the face rig.
:::

## Using the export

### In a DragonBones runtime

- Load all three files. Keep their names as exported: `<name>_tex.json` refers to `<name>_tex.png` by name. To rename a rig, export it again under the new name.
- The armature inside the file has the name you typed when exporting.
- The animations keep their Keyternity names.
- The files are DragonBones 5.5 JSON. Use a runtime that reads that version.
- Before exporting, turn on the style you want the character to wear.
- Check the result in your runtime. Shape animation needs a runtime that plays mesh deform (FFD) animation.

### In Inkternity

[Inkternity](https://github.com/inviti8/inkternity) imports DragonBones rigs as animated components on its canvas, so a character can go there and back:

1. In Inkternity, export the character as a layered PSD.
2. In Keyternity, open the PSD (see [Photoshop import](/rigging/psd-import)), then rig and animate it.
3. Export from the **DragonBones** tab.
4. In Inkternity, use **Import 2D Skeletal Rig** and pick `<name>_ske.json`. Inkternity looks for `<name>_tex.json` and `<name>_tex.png` next to it, so keep the three files together.

The animations appear in Inkternity under their Keyternity names.
