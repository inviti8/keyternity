# Inverse kinematics

Inverse kinematics (IK) lets you pose a chain of bones by moving one target: drag a hand target and the arm follows. In Keyternity, IK is a constraint that you add to the bone at the end of the chain.

## How it works

- The bone you add IK to is the **tip** of the chain, such as a hand or a foot.
- The **chain** is the bones above the tip that IK turns, such as the forearm and upper arm.
- The **target** is a separate bone. IK turns the chain so the tip's origin reaches the target.

Adding IK never moves a bone or its art. The target is created where the tip already is, and a chain that is drawn bent stays bent until you move the target.

## Add IK to a chain

![The Bone panel, with Add IK under Inverse Kinematics](/img/bone-panel.png)

1. Select the bone at the end of the chain, for example the hand. It needs a parent.
2. In the bone panel, open **Inverse Kinematics**.
3. Click **Add IK**.

Keyternity creates a new target bone named after the tip (for example "Hand Target"), placed where the tip is drawn now. The chain length starts at 2 when the tip has at least two bones above it, and at 1 otherwise.

4. Select the target and move it to pose the chain.

In the **Armature** panel, the tip shows an IK icon and the target shows a target icon.

## The settings

![The Inverse Kinematics section of the Bone panel](/img/ik-settings.png)

The settings are in the **Inverse Kinematics** section of the tip bone.

| Setting | What it does |
|---|---|
| Checkbox in the section header | Runs the constraint. Untick it to edit the rest layout of the chain (see below). |
| **Target** | The bone the tip reaches for. Click its name to select it. |
| **Target Space** | What the target follows: **World**, or a bone. |
| **Chain** | How many bones above the tip the IK turns. 2 suits an arm or a leg. |
| **Bend** | Which way the chain bends at its joints. |
| **Weight** | How much the IK applies, from 0 to 1. |
| **Copy Target Rotation** | The tip takes the target's rotation. |
| **Remove IK** | Removes the constraint. The target bone stays in the rig. |

### Chain length

**Chain** lists every length the tip's position in the hierarchy allows, from 1 up to the number of bones above it. With a chain of 1, the single bone above the tip aims at the target.

If the target is out of reach, the chain straightens toward it.

### Targets

**Add IK** makes a target for you. To use a different bone as the target:

1. Click the **Set Target** button (⌖) next to **Target**.
2. Click the bone in the **Armature** panel.

A bone in the chain, or under it, cannot be the target, because moving the chain would move the target too. Keyternity refuses it with a message.

The bin button next to it is **Remove Target**. It clears the target from the constraint; a constraint without a target does nothing, and a warning says so.

When you select a target bone, the bone panel shows **Target of:** with the tip's name. Click the name to jump to the tip.

### Target Space

**Target Space** sets what the target follows.

- **World** keeps the target where it is when the body moves. This grounds feet.
- A bone, such as the chest for an arm, makes the target move with that bone, so the hand follows the upper body.

Switching keeps the target where it is. Keyframes already on the target stay as they are, relative to its new parent. Bones in or under the chain are not offered.

### Bend direction

- **As drawn** bends the chain the way it bends now.
- **CW** turns clockwise at each joint.
- **CCW** turns counter-clockwise at each joint.

Use **CW** or **CCW** when a knee or an elbow flips the wrong way.

### Weight, and switching between IK and FK

**Weight** blends between the IK pose and the keyframed pose: 1 reaches the target, 0 shows the chain's own animated rotations.

To switch a limb between IK and keyframed rotation (FK) during an animation, key **Weight** at 1 where the target should lead and at 0 where your rotation keys should. Values in between blend the two.

### Copy Target Rotation

With **Copy Target Rotation** ticked, the tip takes the target's rotation, like a hand or a foot following its target. Rotate the target to turn the hand or keep a foot flat on the ground.

## How targets are drawn

![IK targets on the canvas](/img/ik-targets.png)

*Each foot has a target, drawn as a circle with a cross. The selected one carries the gizmo.*

On the canvas, an IK target is drawn as a control, not as a bone: a circle with a cross, in the IK target color, with a dotted line to the bone it follows. It is brighter when selected.

The color is **Inverse Kinematics Target Icon** in the **Colors** list in Settings.

## What you can edit while IK is on

While a constraint is running, IK controls:

- the rotation of every bone in the chain
- the position of the tip, and of every chain bone below the first
- the tip's rotation, when **Copy Target Rotation** is ticked

Those fields are greyed out in the bone panel, and the bones cannot be moved or rotated on the canvas. Hovering a greyed-out field explains why. A bone that another bone's IK turns shows **Turned by IK on:** with the tip's name; click it to select the tip.

Bones that IK drives cannot be picked by clicking their point on the canvas, so a target that sits on its tip is the one you pick. Select the driven bones in the **Armature** panel instead.

To change the rest layout of a chain (its bones' positions and rotations):

1. Select the tip bone.
2. Untick the checkbox in the **Inverse Kinematics** header.
3. Edit the bones.
4. Tick the checkbox again.

Scale, and the position of the first bone in the chain, stay editable at all times.

## Animating with IK

- Move the target while animating to key it like any other bone. See [Keyframes](/animation/keyframes).
- **Weight**, **Bend** and **Copy Target Rotation** can be keyed. Change one while animating and it is keyed on the current frame. They appear in the timeline's **IK** group as **IK Weight**, **IK Bend** and **IK Copy Rotation**.
- Rotation keys on the chain's bones are kept. They are the pose that a **Weight** below 1 blends toward.

## Limits

- IK needs a tip with a parent. A root bone cannot have IK.
- The chain is always the bones directly above the tip. It cannot skip a bone or be longer than the number of bones above the tip.
- The target cannot be the tip, a bone in the chain, or a bone under the chain.
- When one chain hangs off another, the parent chain is solved first, so the child chain follows where its parent ends up.

Two warnings can appear in the **Warnings** list: a constraint that has no IK target, and an IK target that is in its own chain or under it.

## Export

- **Armature export** has two IK options. **Bake inverse kinematics** bakes IK into every animation where targets are moved. **Exclude inverse kinematics data**, available once baking is ticked, leaves the constraints out, so a runtime does not mix baked and real-time IK.
- **DragonBones export** always bakes IK into rotations. See [DragonBones](/export/dragonbones).
- Image, video and frame sequence exports render the rig as it is posed on the canvas, IK included.

::: warning
Rigs that use Keyternity's IK constraints do not play on SkelForm runtimes. To use an IK rig in a game engine, export to DragonBones. See [Keyternity and SkelForm](/more/skelform).
:::

Files made in SkelForm, or in older versions of Keyternity, load without their IK. Add the constraints again with **Add IK**.
