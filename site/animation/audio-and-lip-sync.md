# Audio and lip sync

Put recorded dialog on an animation's timeline, hear it as you work, and have Keyternity key the mouth to it. Audio, lip sync from words and transcription are in the desktop app.

## Dialog audio

### Add audio to an animation

1. Select the animation and move to the frame where the line should start.
2. Click **+ Audio** in the timeline's toolbar and pick one or more files. You can also drop an audio file onto the Keyternity window.

Supported formats are wav, mp3, ogg, flac and m4a.

Each file becomes a clip that starts at the current frame. If no animation is selected, Keyternity asks you to select one first.

The audio is saved inside the `.skf` file with the rig, so there are no separate sound files to keep track of.

### The audio lane

Every clip has its own lane on the timeline, showing its waveform. Next to the clip's name are its controls:

| Control | What it does |
| --- | --- |
| The percentage | Volume. Drag left or right to change it; double-click for 100%. |
| **Lip** | Opens lip sync for this clip. It is highlighted when the clip has lip sync. |
| **M** | Mutes the clip. |
| **✕** | Removes the clip. |

To move a clip in time, drag its waveform. It moves by whole frames.

### Hearing the audio

- Play the animation and the audio plays in sync with it.
- Drag along the timeline (scrub) and you hear the dialog under the frame you are on. This is the quickest way to find where a word or a breath falls.

Muted clips are silent in both cases.

### Audio in exports

When you export a video as MP4, the animation's unmuted clips are mixed into it, at the volume set on each lane. See [Exporting](/export/export).

## Lip sync

Lip sync makes mouth keys for one audio clip. It needs two things: a mouth to animate, and either the words of the line or just the clip's loudness.

### What it can animate

Lip sync works on three kinds of mouth:

- **A face rig.** A mesh with a rig made by **Set Up Face**. Nothing more is needed: each mouth shape has a built-in pose of the jaw, corners and lips. See [Shapes and the face rig](/animation/shapes-and-face-rig).
- **Viseme shapes.** A mesh with shapes named after mouth shapes (visemes), such as `AI`, `E`, `O`, `MBP`. **+ Visemes** in the Shapes section adds a set to sculpt, and **Generate Face** with **With visemes** ticked builds them for you.
- **A drawn mouth.** A bone whose texture is swapped between drawings of the mouth. Name the textures after the visemes and assign one of them to the bone. See [Textures and styles](/rigging/textures-and-styles).

For shapes and textures, a name counts as a viseme if it is the viseme's name, optionally with `viseme_` or `mouth_` in front, in any letter case: `MBP`, `mouth_MBP` and `viseme_mbp` all work. A mesh or bone is offered as a mouth once at least three visemes of a set are present.

If a drawn mouth is missing some visemes, those show the rest drawing (or another drawing it does have) instead.

### Viseme sets

A viseme set is the list of mouth shapes your character draws. Every speech sound is mapped onto the shapes of the set you choose.

| Set | Mouth shapes |
| --- | --- |
| **Preston Blair (10)** | `rest`, `MBP`, `FV`, `etc`, `L`, `AI`, `E`, `O`, `U`, `WQ` |
| **Oculus (15)** | `sil`, `PP`, `FF`, `TH`, `DD`, `kk`, `CH`, `SS`, `nn`, `RR`, `aa`, `E`, `I`, `O`, `U` |
| **Simple (5)** | `closed`, `mid`, `open`, `wide`, `round` |

Preston Blair's ten is the default.

### Lip-sync a clip from its words

1. On the clip's audio lane, click **Lip**. The Lip Sync window opens for that clip.
2. Under **Mouth**, choose what the line plays on. Each entry is marked as a face rig, shapes or drawn.
3. For **Timing**, choose **Words**.
4. Choose the **Language** the line is spoken in.
5. Type or paste the line into **The line's words**, punctuation and all. Or click **Transcribe** to have it filled in for you (see [Transcribe](#transcribe)).
6. Click **Generate**.

Keyternity finds the stretches of speech in the clip, spreads the words over them, and spreads each word's sounds over the word. After generating, the words are shown on the audio lane where they were timed, and under **Word timing** in the window.

If the window says there is no mouth to animate yet, set up one of the three kinds of mouth above first.

### Lip-sync a clip from its loudness

For creatures, robots and gibberish, where there are no words:

1. Click **Lip** on the clip's lane.
2. Choose the **Mouth**.
3. For **Timing**, choose **Loudness**.
4. Click **Generate**.

The mouth opens with the clip's loudness.

### Supported languages

Lip sync from words reads English, German, French, Brazilian Portuguese, Finnish and Lithuanian. Each language has its own spelling rules for working out the sounds of a word, so pick the one the line is actually spoken in.

The text rules are ported from [TalkingHead](https://github.com/met4citizen/TalkingHead).

### Settings

Open **Settings** in the Lip Sync window to tune how the mouth moves.

| Setting | What it does |
| --- | --- |
| **Lead** | How many frames the mouth moves ahead of the sound. Mouths read better slightly early. |
| **Minimum hold** | The fewest frames a mouth shape shows, so fast speech does not flicker. Closed lips (M, B, P) are kept anyway. |
| **Smoothing** | How the mouth moves between shapes. **Off (stepped)** snaps from one to the next. **Low** and **Medium** ease over 1 and 2 frames. **High** eases all the way. |
| **Intensity** | Scales every pose, from mumbled to over-enunciated. |
| **Rest after** | Silences at least this long close the mouth. |

### The mouth rig

Open **Mouth rig** in the Lip Sync window to see and change how each viseme is posed.

- **Visemes** chooses the viseme set.
- Each row shows a viseme and what it uses: face rig controls, a shape (◆), or a texture (▣).
- On a face rig, **Use pose** takes a viseme from the face as it is posed right now. Pose the mouth in the Face Rig panel, then click **Use pose** on that viseme's row.
- **Auto** puts one viseme back to its automatic pose.
- **Reset rig to automatic** forgets all the saved poses for this mouth.

Changes here are saved on the mouth itself, so every line that uses this mouth shares them.

### The Lip Sync layer

Generated keys go into the clip's own animation layer, named "Lip Sync:" followed by the clip's name. The layer is locked, and your other layers are not touched. See [Timeline and layers](/animation/timeline-and-layers).

To change the result, change the inputs and generate again:

1. Open the Lip Sync window with **Lip**.
2. Fix a word, pick another mouth, or adjust the settings. The window notes **Changed since generating: Regenerate to apply.**
3. Click **Regenerate**. Only that layer's keys are replaced.

::: tip
Lip sync keys stay where they were generated. If you move a clip along the timeline afterwards, click **Regenerate** so the mouth lines up with the audio again.
:::

### Bake or remove

- **Bake** turns the Lip Sync layer into an ordinary layer that you can edit by hand. After baking it no longer regenerates.
- **Remove** deletes the lip sync and its layer. The audio clip stays.

Bake when the automatic result is close and you want to polish individual keys yourself.

## Transcribe

**Transcribe** listens to the clip and writes down what was said, so you do not have to type the line. It runs on your computer using [whisper.cpp](https://github.com/ggml-org/whisper.cpp).

1. In the Lip Sync window, with **Timing** set to **Words**, choose the **Language**.
2. Pick a model from the list next to **Transcribe**.
3. Click **Transcribe**. The window shows the download progress the first time, then **Listening…**.
4. Check the words and correct any that were misheard.
5. Click **Generate**.

If the words box is empty, the transcription fills it. If you already typed the line, your text is kept, and what was heard is used only to guide the timing. The window then shows **Timing follows what Whisper heard**, with two buttons:

- **Use heard text** replaces your text with what was heard.
- **Forget** discards what was heard, so the words are timed from the clip's loudness alone.

### Models

| Model | Download | Languages |
| --- | --- | --- |
| `tiny.en` | 78 MB | English only |
| `base.en` | 148 MB | English only |
| `small.en` | 488 MB | English only |
| `tiny` | 78 MB | Any |
| `base` | 148 MB | Any |
| `small` | 488 MB | Any |

Bigger models hear better but are slower. The `.en` models are better at English, and always listen for English whatever **Language** is set to. For other languages, pick a model without `.en`. A ✓ marks models you have already downloaded. The default is `base.en`.

### First use

Nothing for transcription is installed with Keyternity.

- **Windows:** the first time you click **Transcribe**, Keyternity downloads whisper.cpp's official build and the model you chose, and checks each against its published checksum.
- **macOS and Linux:** Keyternity uses a `whisper-cli` you have installed (on macOS, `brew install whisper-cpp`). The model is still downloaded for you.
