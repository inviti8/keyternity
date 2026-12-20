# Exporting

Saving keeps your working file; exporting writes files for other programs: a rig for a game runtime, images, spritesheets, video, a DragonBones rig, or a glTF file for 3D software. Everything is in one **Export** window.

## Saving and exporting

**File › Save** (`Ctrl+S`) and **File › Save As** write a `.skf` file. That is your project: bones, meshes, textures, animations with their layers, audio, render cameras and editor settings. Keep it, and keep working in it.

**File › Export** (`Ctrl+E`) writes something for use elsewhere. An export is a copy made for playback, with things baked down, so it is not a replacement for the `.skf`.

On macOS, use `Cmd` in place of `Ctrl`.

::: tip
Saves and exports always use the rest pose. Anything you moved in Pose mode is left out.
:::

## The Export window

![The Export window](/img/export-window.png)

1. Choose **File › Export**.
2. Pick a tab on the left: **Armature**, **Spritesheet**, **Frame Sequence**, **Video**, **DragonBones** or **glTF**.
3. Set the options, then click **Export**.
4. Choose where to save.

| Tab | What you get |
|---|---|
| **Armature** | A `.skfe` rig file with its texture atlases, for game runtimes |
| **Spritesheet** | Every frame packed onto one or more sheets, with data files |
| **Frame Sequence** | One image per frame, in a folder or a zip |
| **Video** | An MP4 or GIF per animation |
| **DragonBones** | A DragonBones 5.5 rig (see [DragonBones](/export/dragonbones)) |
| **glTF** | A `.glb` file for 3D software and engines (see [glTF](/export/gltf)) |

The **Spritesheet**, **Frame Sequence** and **Video** tabs render animations, so they need at least one. With none, they show "Export unavailable - no animations." To export only the rest pose, create an empty animation.

If the rig has warnings, a line such as "2 warning(s)" appears above the buttons. Click it to close the window and see them.

The **Spritesheet**, **Frame Sequence**, **DragonBones** and **glTF** tabs are in the desktop app. The web build has a simpler **Image** tab in their place.

## Armature (.skfe)

The **Armature** tab writes a `.skfe` file: the rig as a runtime plays it. It differs from your `.skf` in these ways:

- Animation layers are baked into one, because runtimes play a single track per animation.
- Inverse kinematics can be baked, if you choose to (below).
- The texture atlas uses the format, padding and color you set here.

Options:

- **Bake inverse kinematics** writes the IK result into every animation where targets move. Use it if IK is only used in animations, or if you are writing your own runtime.
- **Exclude inverse kinematics data** is available once baking is ticked. It leaves the IK setup out, so a runtime cannot apply IK a second time on top of the baked motion.
- **Atlas image format** is PNG or JPG.
- **Clear Color** is for JPG, which has no transparency: the color that stands in for transparent pixels.
- **Padding** is the space between textures on the atlas.

The IK and atlas format options go back to their defaults after each export.

## Spritesheet and Frame Sequence

![The Spritesheet tab of the Export window](/img/export-spritesheet.png)

These two tabs render the chosen animations frame by frame. **Frame Sequence** writes one image per frame. **Spritesheet** packs the same frames onto sheets. They share most options.

To export:

1. Pick a **Camera**: one of your render cameras, or **Auto (fit animations)**, which fits a frame around every frame of the chosen animations.
2. Set **Output Size** as a percent of the camera, or as a width or height in pixels. The note below it shows the result.
3. Set **Format**: PNG (lossless, transparent), WebP (lossless and smaller, transparent) or JPG (smallest, no transparency; you also set **Quality**).
4. Choose **Output**: **Folder** or **Zip**.
5. Tick the animations you want and click **Export**.

Other options on both tabs:

- **Every Nth Frame**: 1 renders every frame, 2 every other frame, and so on. The data files record how long each image lasts.
- **Skip Last Frame** leaves out each animation's last frame, for loops whose last frame repeats the first.
- **File Name** (Frame Sequence) or **Frame Names** (Spritesheet) is a pattern. `{anim}` is the animation's name, `{index}` the image's number and `{frame}` the animation frame it shows. **Digits** sets the zero-padding and **Start At** the first number.
- **Phaser Files** also writes a Phaser 3 loader pack and animations file.
- **Godot SpriteFrames** also writes a Godot 4 SpriteFrames resource. **Godot Folder** is where the files will sit in your Godot project, for example `res://art/alice/`.

Only on **Frame Sequence**:

- **Folder per Animation** puts each animation's frames in its own folder.

Only on **Spritesheet**:

- **Trim and Pack** crops each frame to its visible pixels and packs them tightly, for smaller sheets.
- **Columns**: **Auto** makes each sheet as square as it can; **Fixed** sets how many frames go across. Not available with **Trim and Pack**.
- **Max Sheet Size** is the largest a sheet can be, per side. Frames that do not fit go on more sheets. 4096 suits most engines.
- **Padding** is the gap in pixels between frames, so neighbours do not bleed into each other.
- **Sheets per Animation** starts a new sheet for each animation.

A line under the options tells you what will be written: how many images or sheets, and the first file name or sheet size. If something cannot be exported as set, the reason appears there.

Every export also writes `<rig>_frames.json`, with the frame size, pivot, and each frame's file and duration. Spritesheets also write `<rig>_atlas.json`, which Phaser, PixiJS and other engines load.

When the export finishes, a summary shows where the files went, with the values to enter in Phaser, Godot 4 and Unity.

Before exporting, Keyternity checks two things and asks you:

- If some frames go outside the chosen camera, it lists them. You can export anyway, or select the camera and use **Fit to Animations**.
- If files with the same names are already in the folder, it asks before overwriting them.

Your settings on these tabs are saved with the rig.

For more on these exports, see [Frame sequences](/animation/frame-sequences).

### Export Again

After a Frame Sequence or Spritesheet export, **File › Export Again** (`Ctrl+Shift+E`) appears. It repeats the last one with the same settings, to the same folder or zip, and overwrites the files without asking. Use it while you adjust an animation and check it in your game.

If there is no earlier export to repeat, the shortcut opens the Export window.

## Choosing which animations to export

The **Spritesheet**, **Frame Sequence** and **Video** tabs end with an **Animations** list.

- Tick an animation to include it. On the desktop, all are ticked when the window opens.
- On **Spritesheet** and **Frame Sequence**, each ticked animation also has two frame numbers: the first and last frame to export. Change them to export part of an animation.
- On **Video**, each row shows the animation's FPS and length in frames.

Animation layers are combined in every export, as they are in playback. An animation is exported up to its end frame.

## Render cameras

A render camera is a named rectangle on the canvas. It sets what the Frame Sequence and Spritesheet exports render, and at what size. One camera used for all of a character's animations keeps them the same size and lined up in a game.

To add one:

1. Choose **View › Add Render Camera**. The new camera is fitted around the rest pose and selected.
2. Drag its edge or label to move it, its handles to resize it, and the crosshair to move its pivot.
3. Adjust it in the **Render Camera** panel, or click **Fit to Rest Pose** or **Fit to Animations**.

Useful settings in the panel:

- **Scale** is output pixels per world unit. 1 renders the art at its own size.
- **Resizing** sets what dragging a handle changes. **Keep Scale** grows the frame and keeps the character's size in pixels. **Keep Resolution** keeps the frame's pixel size and scales the character.
- **Round Size To** keeps the resolution a multiple of a number. Some engines prefer multiples of 4 or more.
- **Background** is the fill color, or **Transparent**.
- **Follow** makes the camera follow a bone, such as the root or hips, through animations. A walk that crosses the canvas then stays in frame and exports in place, and the data file records how far the bone moved so a game can move the sprite.

Cameras are listed under **Render Cameras** in the Armature panel. **View › Show Render Cameras** and **View › Hide Render Cameras** show or hide them on the canvas. They are saved in your `.skf`. [Frame sequences](/animation/frame-sequences) covers cameras in more detail.

In the Export window, pick the camera under **Camera** on the **Spritesheet** or **Frame Sequence** tab.

::: tip
The **Video** tab does not use render cameras. It frames each animation automatically (see below).
:::

## Video (MP4 and GIF)

![The Video tab of the Export window](/img/export-video.png)

The **Video** tab writes one video per ticked animation.

1. Choose **Format**: **MP4** or **GIF**.
2. Set **Resolution**, the width and height in pixels. Use even numbers for MP4.
3. For MP4, set **Background Color**, and **Cycles**, the number of times the animation repeats in the video. These two do not apply to GIF.
4. Tick the animations to export.
5. Click **Export** and type a name.

The name you type becomes a folder. Inside it you get one file per animation, named after the animation, such as `walk.mp4`.

::: warning
If a folder with that name already exists in that place, it is deleted and made again. Type a new name, not the name of a folder you want to keep.
:::

The video is framed automatically around the character's movement. With **Use global boundaries** ticked, every animation is framed the same way, around all of the rig's animations, so the videos match each other. Without it, each animation is framed on its own.

An MP4 includes the animation's audio clips, except muted ones. A GIF has no sound.

### FFmpeg

Video export needs FFmpeg, a free video tool. Keyternity does not come with it.

**On Windows**

1. Open **File › Export** and the **Video** tab.
2. Click **Download ffmpeg**.
3. Wait for "FFmpeg is installed and verified."

This downloads the official FFmpeg build from gyan.dev, about 108 MB. Keyternity checks the download against the build's known SHA-256 checksum and installs nothing if it does not match. FFmpeg goes into Keyternity's data folder (`%APPDATA%\keyternity\keyternity\data\ffmpeg`), not into the program folder. You only do this once. The Keyternity installer does not download FFmpeg.

If you already have FFmpeg, tick **Use system ffmpeg** to use the one on your `PATH` instead of the downloaded one.

**On Linux and macOS**

Keyternity uses the FFmpeg installed on your system.

- Linux: install `ffmpeg` with your package manager.
- macOS: `brew install ffmpeg`.

### If a video export fails

A failed video export may not show an error. If the folder is empty or the video will not play, try these in order:

1. **Check FFmpeg.** On Windows, the text under **Download ffmpeg** says whether it is installed. If it is, click **Download ffmpeg** again to replace it. On Linux and macOS, run `ffmpeg -version` in a terminal to confirm it is installed.
2. **Check Use system ffmpeg** (Windows). If it is ticked, FFmpeg must be on your `PATH`. Untick it to use the downloaded one.
3. **Use an even Resolution**, such as 512 x 512, for MP4.
4. **Type a new folder name**, in a place you can write to.
5. **Try the other format.** If MP4 fails, try GIF, or the reverse.
6. **Export a Frame Sequence instead**, and turn the images into a video with a video editor or converter.
