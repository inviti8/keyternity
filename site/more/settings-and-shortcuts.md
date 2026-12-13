# Settings and shortcuts

This page lists what each section of the Settings window controls, and the default keyboard shortcuts.

## The Settings window

Click **Settings** in the top bar to open it. The sections are listed down the left side.

- Changes are previewed as you make them. Click **Apply** to keep them, or **Cancel** to put everything back.
- Most sections have a **Default** button that resets that section.
- Hover over a label marked with ℹ for an explanation.

Your settings are stored in the config folder. To open it, choose **Help > Config Folder**.

## User Interface

| Setting | What it controls |
| --- | --- |
| **UI Scale:** | The size of the whole interface. 1 is normal size. |
| **Layout:** | Where the panels sit. **Split** puts the Armature panel on the left and the Bone panel on the right. **Right** puts both on the right, and **Left** puts both on the left. |

## Editing

![Settings: Editing](/img/settings-editing.png)

| Setting | What it controls |
| --- | --- |
| **Edit while animating** | By default, edits are not recorded while an animation is playing, to prevent accidents. Tick this to allow editing during playback. |
| **Rotation snap step (degrees):** | The step a bone's rotation snaps to while you hold the snapping key. The default is 22.5. |
| **Bone translucency:** | How transparent, from 0 to 1, the bones you have not selected are. |

Under **Transform Gizmo**:

| Setting | What it controls |
| --- | --- |
| **Center point radius:** | The size of the point at a bone's origin. |
| **Gizmo radius:** | The size of the transform gizmo on the selected bone. |

See [The transform gizmo](/rigging/bones#the-transform-gizmo).

## Rendering

![Settings: Rendering](/img/settings-rendering.png)

The eye icon beside the heading makes the Settings window translucent, so you can see the canvas change behind it.

| Setting | What it controls |
| --- | --- |
| **Gridline gap (pixels):** | The spacing of the canvas grid. |
| **Pixel Magnification:** | Draws the canvas at a lower resolution with larger pixels. The resulting resolution is shown beside the field. 1 is off. |
| **Render gridline in front:** | Draws the grid over the rig instead of behind it. |
| **Show textured bones as attachments** | Draws bones that show a texture as a small dot with a thin line to their parent, instead of a full bone. See [Bones](/rigging/bones#show-textured-bones-as-attachments). |
| **Mesh edges:** | How mesh edges are drawn: **Dotted**, **Dashed** or **Solid**. |
| **Mesh edge width (pixels):** | The thickness of mesh edges, from 1 to 4. |
| **Mesh vertex size (x center point):** | The size of mesh vertices, as a multiple of the center point's size. |
| **Mesh edge outline** | Adds a faint dark outline along mesh edges, so they stay visible on light and dark art. |
| **Color bind vertices by weight** | While a bind is selected, gives each of its vertices its own color, matching its row in the bind panel. A pale tint means weight 0; full color means weight 1. |

The mesh settings are explained in [Meshes](/rigging/meshes) and [Skinning](/rigging/skinning).

## Keyboard

![Settings: Keyboard](/img/settings-keyboard.png)

Every shortcut in the tables below can be changed here.

To change a shortcut:

1. Click the button showing its key. It changes to `...`.
2. Press the new key.
3. Use the dropdown beside it to choose a modifier: **None**, **Ctrl/Cmd**, **Ctrl/Control**, **Alt/Option** or **Shift**.
4. Click **Apply**.

The three "(Hold)" entries have only a modifier, with no key.

Click **Default** to restore all the default shortcuts.

## Colors

Sets the colors of the interface and of the canvas. Click a swatch to pick a color. **Default** restores the original colors.

- Under **User Interface**: **Main**, **Light Accent**, **Dark Accent**, **Text**, **Frameline**, **Gradient**, **Link**, **Warning Text**, and the icon colors **Inverse Kinematics Icon**, **Mesh Deformation Icon**, **Texture Icon** and **Inverse Kinematics Target Icon**.
- Under **Rendering**: **Background**, **Gridline**, **Center Point**, **Inactive Center Point**, **Transform Gizmo Ring**, **Mesh Base**, **Mesh Edge**, **Bound Vertex** and **Attachment Point**.

## Miscellaneous

| Setting | What it controls |
| --- | --- |
| **Autosave frequency (seconds):** | The shortest time between two automatic backups. The default is 5. Desktop app only. See [Autosave and recent files](/guide/interface#autosave-and-recent-files). |
| **Select exact bone in click** | By default, clicking a bone named "Texture" (in any letter case) on the canvas selects its parent. Tick this to select the bone itself. |
| **Keep texture name after renaming** | By default, renaming a texture also updates the bones that use it. Tick this to keep the old texture name on those bones. |
| **Use fallback language** | By default, text that is missing from the current language is shown in English. Tick this to show the text's key instead. |
| **Clear recent files** | Empties the recent files list on the startup window. |

## Agent

![Settings: Agent](/img/settings-agent.png)

Desktop app only. Controls whether an AI agent, such as Claude Code, can work on the rig you have open.

| Setting | What it controls |
| --- | --- |
| **Agent access** | Runs a local server while Keyternity is open, on this computer only, so an agent you have set up can use Keyternity's tools. |
| **Read-only** | The agent can look at the rig but not change it. |
| **Port** | The server's port. If it is taken, the next free one of the following nine is used. |
| **Copy Command** | Copies the command that connects Claude Code. Run it once in a terminal. |
| **Regenerate Token** | Makes a new access token when you click **Apply**. Agents set up with the old token can no longer connect until you add the new command. |

The section also shows whether the server is running, and at what address. See [AI agent](/more/ai-agent).

## Voices

![Settings: Voices](/img/settings-voices.png)

Desktop app only. Sets up voice generation for dialog lines.

- **Kokoro**: the voice model that speaks on this computer. Choose which model to use; a tick marks the ones already downloaded.
- **Hosted voices**: the **Address** and **Key** of the hosted voice service. Leave both blank for the defaults.
- **Wallet**: the wallet that pays for hosted voices, with its **Address**, balance, **Pay for GPU time from this wallet**, the **At most** price limit, **Show recovery words** and **Restore another wallet…**.
- **Chatterbox**: **Run with** sets how the optional voice-cloning helper is run.

See [Voices](/animation/voices).

## Default keyboard shortcuts

On macOS, use <kbd>Cmd</kbd> wherever this page says <kbd>Ctrl</kbd>.

### General

| Action | Shortcut |
| --- | --- |
| Zoom Camera In | <kbd>=</kbd> |
| Zoom Camera Out | <kbd>-</kbd> |
| Undo | <kbd>Ctrl</kbd>+<kbd>Z</kbd> |
| Redo | <kbd>Ctrl</kbd>+<kbd>Y</kbd> |
| Save | <kbd>Ctrl</kbd>+<kbd>S</kbd> |
| Save As | <kbd>Shift</kbd>+<kbd>S</kbd> |
| Export | <kbd>Ctrl</kbd>+<kbd>E</kbd> |
| Open | <kbd>Ctrl</kbd>+<kbd>O</kbd> |
| Cancel | <kbd>Esc</kbd> |
| Delete | <kbd>Backspace</kbd> |
| Yes (in a Yes/No question) | <kbd>Space</kbd> |
| Copy | <kbd>Ctrl</kbd>+<kbd>C</kbd> |
| Paste | <kbd>Ctrl</kbd>+<kbd>V</kbd> |

### Editing

| Action | Shortcut |
| --- | --- |
| Move Mode | <kbd>Q</kbd> |
| Rotate Mode | <kbd>W</kbd> |
| Scale Mode | <kbd>E</kbd> |
| (Hold) Edit Mode Modifier | <kbd>Shift</kbd> |
| (Hold) Edit Mode Snapping | <kbd>Ctrl</kbd> |
| Toggle Editing Pivot | <kbd>R</kbd> |
| Next Bone | <kbd>Z</kbd> |
| Previous Bone | <kbd>X</kbd> |
| Toggle Bone Fold | <kbd>C</kbd> |
| Toggle Editing Vertices | <kbd>V</kbd> |
| Pan Tool | <kbd>H</kbd> |
| Eraser Tool | <kbd>Shift</kbd>+<kbd>K</kbd> |
| Envelope Tool | <kbd>Shift</kbd>+<kbd>E</kbd> |
| Paint Weights Tool | <kbd>Shift</kbd>+<kbd>W</kbd> |
| Set Key | <kbd>I</kbd> |
| Key All | <kbd>Shift</kbd>+<kbd>I</kbd> |
| Delete Key | <kbd>Alt</kbd>+<kbd>I</kbd> |
| Pen Tool | <kbd>K</kbd> |
| Extrude Bone | <kbd>B</kbd> |
| Fit View | <kbd>Home</kbd> |

### Keyframe Editor

| Action | Shortcut |
| --- | --- |
| Next Animation Frame | <kbd>F</kbd> |
| Previous Animation Frame | <kbd>D</kbd> |
| Next Keyframe | <kbd>Shift</kbd>+<kbd>F</kbd> |
| Previous Keyframe | <kbd>Shift</kbd>+<kbd>D</kbd> |
| Toggle Animation Mode | <kbd>A</kbd> |
| Play Animation | <kbd>Space</kbd> |
| (Hold) Timeline Zoom Mode | <kbd>Ctrl</kbd> |

Hold the Timeline Zoom Mode key and scroll over the timeline to zoom it instead of scrolling it.

### Fixed shortcuts

These are not listed in **Settings > Keyboard** and cannot be changed there.

| Action | Shortcut |
| --- | --- |
| Export Again | <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd> |
| Pan the canvas | Drag with the right mouse button |
| Zoom the canvas | Scroll wheel |
| Fit the animation in the timeline | <kbd>Home</kbd>, with the pointer over the timeline |
| Fit the selected keys in the timeline | <kbd>Shift</kbd>+<kbd>Home</kbd>, with the pointer over the timeline |
| Scale the selected keys in time | <kbd>S</kbd>, with the pointer over the timeline |
| Pen tool: apply | <kbd>Enter</kbd> |
| Pen tool: remove the last point | <kbd>Backspace</kbd> |
| Pen tool: 45° lock | <kbd>C</kbd> |
| Pen tool: end the current cut | Right-click |
| Paint Weights: smaller or larger brush | <kbd>[</kbd> and <kbd>]</kbd> |

The Pen, Eraser, Envelope and Paint Weights tools also use <kbd>Shift</kbd> and <kbd>Ctrl</kbd> while you work. Hover over a tool's button in the canvas toolbar to see them, or see [Meshes](/rigging/meshes) and [Skinning](/rigging/skinning).
