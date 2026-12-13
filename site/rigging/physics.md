# Physics

Physics makes a bone lag behind and sway as the rig moves, without keyframes. Use it for secondary motion such as tails, clothes and hair.

## Where the settings are

Select a bone and open the **Physics** section at the bottom of the bone panel. Each setting has a number field and a slider, and each bone has its own values. A value of 0 turns that effect off.

Physics runs live on the canvas, so you see the result as soon as you move the rig or play an animation.

## The settings

| Setting | Range | What it does |
|---|---|---|
| **Position Damping** | 0 to 200 | The bone follows its position with a delay instead of snapping to it. Higher values make it catch up more slowly. |
| **Ratio** (under Position Damping) | -1 to 1 | Reduces the damping on one axis: toward -1 there is less on Y, toward 1 less on X. The panel shows the resulting X : Y ratio. Shown once Position Damping is above 0. |
| **Scale Damping** | 0 to 200 | The same delay, applied to the bone's scale. |
| **Ratio** (under Scale Damping) | -1 to 1 | The same per-axis ratio, for scale. Shown once Scale Damping is above 0. |
| **Rotation Damping** | 0 to 200 | The bone turns toward its rotation gradually. Higher values make it turn more slowly. |
| **Sway Factor** | 0 to 10 | When the bone's parent moves, the bone sways against the momentum. Higher values sway more. Only bones with a parent have this setting. |
| **Sway Bounce** | 0 to 1 | Makes the sway overshoot and swing back before it settles. Shown once Sway Factor is above 0. |

## Things to know

- While you drag a bone that has physics with Move, Rotate or Scale, its physics is paused so the bone stays under your control.
- Physics is not included in [DragonBones](/export/dragonbones) exports.
