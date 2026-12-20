# glTF

glTF is the common format for 3D software and engines: Blender, Godot, Unity, Unreal, three.js and Babylon.js all read it. Exporting to glTF puts your rig in a 3D scene as a set of flat, textured, animated meshes.

**File › Export › glTF** writes a single `.glb` file with the meshes, the textures and every animation inside it.

![The glTF tab of the Export window](/img/export-gltf.png)

## What you get

The export is **baked**. Each animation is sampled on every one of its frames, posed exactly as Keyternity poses it, and written as one key per frame. Inverse kinematics, layers, easing curves and face rigs are all applied before the keys are written, so the file plays the way the animation looks in the editor without the other program needing to know about any of them.

| In Keyternity | In the glTF file |
| --- | --- |
| A bone with a texture | A textured mesh (a quad, or your edited mesh) |
| A mesh bound to bones | A skinned mesh, with its weights |
| Shapes | Morph targets (shape keys), with their weights keyed |
| Draw order (z-index) | Depth: each part sits a little nearer the viewer than the one below it |
| Hiding a bone | The part is scaled to nothing while hidden |
| A texture swapped by a key | One mesh per texture; only the current one shows |
| Tint | The material's colour (the setup tint) |
| Animations | One glTF animation each, named as in Keyternity |

Bones without a texture are not written as objects of their own. Their motion is already in the parts they move.

## Options

- **Pixels per unit**: how many pixels make one unit in the 3D scene. One unit is a metre in most 3D software, so at the default of 100, a character 500 pixels tall stands 5 units high.
- **Layer spacing**: 3D engines have no draw order; they decide what is in front by depth. Parts are stacked along the depth axis in Keyternity's draw order, this far apart (in units). The default is small enough to look flat from the front. Raise it if parts flicker or sort wrongly in your engine.
- **Hard edges (alpha cutout)**: off, materials are alpha blended: soft edges, and the engine sorts the parts by depth, which most do well. On, each pixel is either solid or invisible: edges are harder, but parts can never sort wrongly.

## Draw order

When a key changes a bone's z-index, the part moves to its new depth on that frame. Depth and visibility are keyed in steps, so a part never slides through another one between frames.

If the order looks wrong in your engine, check these first:

- The camera should look at the front of the character (down the −Z axis in glTF terms).
- For blended materials, the engine must sort transparent objects by depth. If it sorts by object centre and gets it wrong, raise **Layer spacing** or switch on **Hard edges**.

## What is left out

glTF has no equivalent for these, so they are not exported. If your rig uses any of them, Keyternity lists what was left out after the export.

- **Physics**: bones with physics follow their keys only.
- **Tint keys**: parts keep their setup tint for the whole animation.
- **Audio** and lip-sync clips. The mouth shapes that lip sync produced are exported like any other keys.
- **More than 4 bones on one vertex**: glTF allows 4, so the smallest weights are dropped.
- **Inactive styles**: only the active style's textures are exported.

The file is for playback. You can't bring a `.glb` back into Keyternity, so keep your `.skf`.

## Opening the file

- **Blender**: File › Import › glTF 2.0. Each animation arrives as actions; play them from the Dope Sheet's Action Editor or the NLA editor.
- **Godot**: drop the `.glb` in the project; the animations appear in an AnimationPlayer.
- **three.js**: load with `GLTFLoader` and play the clips with an `AnimationMixer`.
- To check a file quickly, drop it on an online viewer such as [gltf-viewer.donmccurdy.com](https://gltf-viewer.donmccurdy.com/).
