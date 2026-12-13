# Frame sequences

A frame sequence is an animation rendered to numbered image files, one image per frame. Game engines, compositing tools and video editors can use the images directly, without a Keyternity runtime.

Frame sequences are something you export, not something you import or key. You animate with bones and keys as usual (see [Keyframes](/animation/keyframes)), then render the result. Frame sequence export is in the desktop app.

## How frames are rendered

- Each image shows one frame of an animation, from frame 0 to the animation's last frame. The last frame is its **End**, or its last key if no End is set. See [the End frame](/animation/timeline-and-layers#the-end-frame).
- Images are rendered at the animation's own frame rate. There is no separate export frame rate. To get fewer images, use **Every Nth Frame**.
- What you see on the canvas is what is rendered. Animation layers, loops and generators are combined into the final pose. See [Timeline and layers](/animation/timeline-and-layers#layers-and-exporting).
- A render camera decides what area is rendered and at what size.

## Render cameras

A render camera is a rectangle on the canvas. Everything inside it is rendered, at the camera's resolution. Every animation exported through the same camera has the same image size, scale and pivot, so a walk and an idle line up in a game.

You do not have to make one. With the camera set to **Auto (fit animations)**, the export fits a temporary camera around every frame of the chosen animations.

### Add a camera

Do one of these:

- Click the **Render Cameras** button on the toolbar. If the rig has no camera yet, this adds one.
- Choose **View > Add Render Camera**.
- Click **+** next to **Render Cameras** in the Armature panel.

Use the toolbar button, or **View > Show Render Cameras** and **Hide Render Cameras**, to show or hide the cameras on the canvas.

### Place a camera

- Drag the camera's edge or its label to move it.
- Drag its handles to resize it.
- Drag the crosshair to move its pivot. The pivot is the point in the image that a game engine uses to position the sprite.

### Camera settings

Select a camera to see its settings in the side panel:

| Setting | What it does |
|---|---|
| **Name** | The name shown on the canvas and in the Export window. |
| **Position** | Where the camera's centre is. |
| **Resolution** | The image size in pixels. |
| **Scale** | Output pixels per world unit. 1 renders the art at its own size. |
| **Pivot** | The pivot's position. |
| **Resizing** | What dragging a handle changes. **Keep Scale** makes the frame bigger or smaller in pixels, and the character keeps its size. **Keep Resolution** keeps the frame the same size in pixels, and scales the character to fit. |
| **Round Size To** | Keeps the resolution a multiple of this number. Video needs even sizes (2). Some engines prefer multiples of 4 or more. |
| **Background** | **Transparent**, or a colour. |
| **Follow** | A bone for the camera to follow through animations, such as the root or hips. |
| **Follow on** | Which axes the camera follows the bone on. |

The buttons below the settings:

- **Fit to Rest Pose** fits the camera around the rig's rest pose, with a little padding.
- **Fit to Animations** fits the camera around every frame of every animation, with a little padding.
- **Duplicate** and **Delete**.

### Animations that move across the canvas

A walk or jump that travels across the canvas would leave a fixed camera. Set **Follow** to a bone such as the root or hips. The camera then moves with that bone, and the animation is exported in place. The exported data file records how far the bone moved on each frame (as `root_motion`), so a game can move the sprite itself.

## Export a frame sequence

![The Frame Sequence tab of the Export window](/img/export-frame-sequence.png)

1. Choose **File > Export**, or press <kbd>Ctrl</kbd>+<kbd>E</kbd>.
2. Open the **Frame Sequence** tab.
3. Set the options described below.
4. Under **Animations**, tick the animations to export. For each one you can type a start and end frame to export only part of it.
5. Check the note under the options. It shows how many images will be written and the name of the first one. If the options cannot work, it shows the reason instead, for example when no animation is chosen.
6. Click **Export** and choose a folder, or a file name for a zip.

A progress message shows how many frames have been written. When the export finishes, a summary shows the number of frames, their size, where they were written, and the values to enter in Phaser, Godot and Unity.

::: tip
The Export window needs at least one animation. To export only the rest pose, create an empty animation.
:::

### Options

| Option | What it does |
|---|---|
| **Camera** | The render camera that frames the export, or **Auto (fit animations)**. |
| **Output Size** | Resizes the images while keeping the camera's proportions. Choose **Percent** of the camera, or a **Width (px)** or **Height (px)**. The line below shows the resulting size. |
| **Every Nth Frame** | 1 renders every frame. 2 renders every other frame ("on twos"). Each image then lasts two frames, and the data files record that, so the playback speed stays right. |
| **Skip Last Frame** | Leaves out each animation's last frame. Use it for loops whose last frame repeats the first. |
| **Output** | **Folder** or **Zip**. |
| **Folder per Animation** | Puts each animation's images in a folder named after the animation. |
| **File Name** | The name pattern for the images. `{anim}` is the animation's name, `{index}` is the image's number, and `{frame}` is the animation frame it shows. The pattern needs `{index}` or `{frame}`. |
| **Digits** | How many digits the numbers are padded to, from 1 to 6. |
| **Start At** | Whether numbering starts at 0 or 1. |
| **Format** | **PNG** is lossless, with transparency. **WebP** is lossless and smaller, with transparency. **JPG** is the smallest, has no transparency, and has a **Quality** setting. JPG images are filled with the camera's background colour, or white. |
| **Phaser Files** | Also writes a Phaser 3 loader pack and an animations file. |
| **Godot SpriteFrames** | Also writes a Godot 4 SpriteFrames resource for an AnimatedSprite2D, with every animation at its speed. |
| **Godot Folder** | Appears when **Godot SpriteFrames** is on. Where the exported files will be in your Godot project, for example `res://art/alice/`. The resource refers to the images by this path. |

With the default settings, images are PNG files named like `walk_0000.png`, `walk_0001.png`, in a folder per animation.

The difference between `{index}` and `{frame}` shows when you render every Nth frame. With **Every Nth Frame** set to 2, `{index}` counts 0, 1, 2 and `{frame}` counts 0, 2, 4.

Smaller output sizes are rendered larger and then scaled down smoothly, so thin lines stay clean.

### Files that are written

Besides the images, every export writes a data file. In these names, `<rig>` stands for the name of your saved project file, or `rig` if the project has not been saved yet.

| File | When | Contents |
|---|---|---|
| `<rig>_frames.json` | Always | The image size, the pivot, and each frame's file and duration. |
| `<rig>_pack.json` and `<rig>_anims.json` | With **Phaser Files** | A Phaser 3 loader pack and the animations. |
| `<rig>.tres` | With **Godot SpriteFrames** | A Godot 4 SpriteFrames resource. |

### Warnings you may see

- **Frames outside the camera.** If you chose a camera and some frames go outside it, Keyternity lists those frames before exporting. Choose **Yes** to export anyway, with those frames cut off. To fix it, choose **No**, select the camera and click **Fit to Animations**. This check does not apply to **Auto (fit animations)**, which always fits every frame.
- **Files with the same names.** If the folder already holds files with the same names as this export's images, Keyternity asks before overwriting them. It never removes the folder or other files in it.

## Export again

After you change an animation, you can repeat the last export without opening the Export window.

Choose **File > Export Again**, or press <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd>. This runs the last frame sequence or spritesheet export with the same options, to the same folder or zip, and overwrites the earlier files without asking.

**Export Again** appears in the File menu once you have exported a frame sequence or spritesheet. The export options are remembered with the project.

## Using the images

- **Video and compositing tools:** a zero-padded PNG sequence with transparency imports as an image sequence in most editors. No extra files are needed.
- **Phaser:** turn on **Phaser Files**. The export summary includes the loading code.
- **Godot 4:** turn on **Godot SpriteFrames**, set **Godot Folder**, and use the `.tres` file on an AnimatedSprite2D. The summary gives the Offset to set on the node so the pivot sits on it.
- **Unity:** the summary gives the custom pivot to set on the sprites.

## Related exports

The **Spritesheet** tab uses the same camera, size, frame and naming options, and packs the images onto sheets instead of writing them one by one. The **Video** tab renders MP4 or GIF. Both are covered in [Exporting](/export/export).
