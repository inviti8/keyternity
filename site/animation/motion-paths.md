# Motion paths

A motion path lets you **draw** where a bone travels instead of keying it frame by frame. Picture a bee that flies from one flower to another and back: you draw the flight as a curve, and each point on the curve says how long the bee takes to get there, how long it stays, and what it does on the way.

![A motion path on the canvas, with its settings](/img/motion-path-tool.png)

## Drawing a path

1. Switch to **Animation** mode and open an animation.
2. Select the bone that should travel. Any bone works, including an IK target.
3. Choose the **Motion Path** tool on the toolbar (`M`).
4. Click on the canvas. The path starts where the bone is and runs to your click.
5. Keep clicking to add points. **Click and drag** to make a point a curve.
6. Press `Enter` to finish, or click the first point to close the path into a loop.

The path is drawn in light blue. The white dots along it are the bone's position on every frame: dots close together mean slow, dots far apart mean fast, and a pile of dots is a wait.

Points are diamonds: **green** for the first, **red** for the last, **yellow** between. A ring around a point means the bone holds there.

## Reshaping

With the Motion Path tool active:

| To | Do this |
| --- | --- |
| Move a point | Drag it |
| Curve a straight point | `Alt`-drag out of it, or double-click it |
| Bend the path | Select a curved point and drag one of its handles |
| Bend one side only | Hold `Alt` while dragging a handle |
| Add a point | Click the path |
| Remove a point | Select it and press `Delete` |
| Switch corner, smooth and cusp | Double-click the point |
| Carry on drawing | Select the last point, then click where the path should go next (or **Add Points** in the panel) |

Changing the shape never changes the speed. The bone moves by distance along the path, so a point's time is the time it takes however the curve is pulled.

## What a point carries

Select a point to see its settings in the panel on the right.

- **Travel**: seconds to get here from the previous point.
- **Hold**: seconds to stay here before moving on.
- **Scale**: the bone's size here, as a multiple of its own. It changes gradually between points, so a bee can shrink as it flies away.
- **Follow**: how much the bone turns to point along the path. 0 keeps its own rotation, 1 points along the path, values between lean into the turns.
- **Easing**: how speed changes on the way to the next point: steady, start slowly, arrive slowly, or both.
- **Z-index**: tick it to change the draw order from this point on, for passing behind or in front of something.
- **Shape**: corner, smooth or cusp.

## The whole path

- **Repeat**: **Once** stays at the end. **Loop** starts again from the first point. **Ping-pong** travels back along the same path.
- **Closed**: the last point joins the first, so the bone comes back by another route. The first point's Travel is the time for that last stretch.
- **Start**: how long into the animation before the bone sets off.
- **Flip on the way back**: mirrors the bone while it travels the other way, so it never flies backwards. It flips at a point, never between two.
- **Art faces**: the direction the art is drawn facing (0° is right, 90° is up). Follow and Flip use it.
- **One pass**: how long the path takes, from its points.

For the bee, a closed path with **Loop** goes out one way and back another. An open path with **Ping-pong** goes there and back along the same line.

If a pass doesn't fit the animation's length, the bone will jump when the animation restarts. The panel warns you, and **Fit Animation to Path** sets the animation's end to a whole number of passes. An animation with nothing but a path is as long as one pass.

## Timing on the timeline

A path lives on a [layer](/animation/timeline-and-layers), and its points show on that layer's row:

![A path's points on its layer's row of the timeline](/img/motion-path-timeline.png)

- A diamond is where a point is reached; a bar is its hold. The ring at the end is a closed path getting back to its first point.
- **Drag a diamond** to change that point's travel time. Points after it keep their own times, so they move along with it.
- **`Alt`-drag** moves a point between its neighbours without moving them.
- **Drag the end of a bar** to change the hold.
- Drag the first diamond to change when the path starts.

The canvas and the timeline show the same numbers; use whichever is easier.

## Paths, keys and layers

- A path takes the place of **position keys** for its bone on its layer. Scale, rotation and z-index are only driven if a point asks for them, so you can still key the rest by hand.
- **Generators add on top.** A Wave on Position Y makes the bee bob along its flight.
- On an **Additive** layer the path's movement is added to whatever is below it.
- **Path from Keys** (shown in the panel for a bone that has position keys and no path) turns keys you already made into a path, with a point at each keyed frame.
- **Bake to Keys** turns the path back into ordinary keys.

## Looping a few keys

Wings, a tail wag or a blinking light are a few keys that should repeat for as long as the animation runs.

1. Key the cycle once, for example wings up, level and down.
2. Select those keys on the timeline and right-click.
3. Choose **Loop Keys**, or **Loop Keys (Ping-pong)**.

The keys move to their own [Looped layer](/animation/timeline-and-layers) and repeat under the whole animation. **Ping-pong** plays them forward then backward, so three keys make a full wing beat with no copies. You can switch between the two later in the layer's settings.

## Exporting

Every export bakes paths into the result, sampled on each frame, so they play the same everywhere: [glTF](/export/gltf), [DragonBones](/export/dragonbones), video, frame sequences and spritesheets. The `.skf` keeps the path itself, so it stays editable.
