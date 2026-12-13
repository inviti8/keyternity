# Keyternity and SkelForm

Keyternity is a fork of [SkelForm](https://github.com/Retropaint/SkelForm) by
Retropaint. The two are developed independently.

## What they share

Keyternity's editor, renderer, bones, meshes, styles and export began as
SkelForm's, and rigs are still saved as `.skf` files, SkelForm's format.

## What differs

Keyternity adds, among other things: inverse kinematics constraints, one-click
skinning with envelopes and weight painting, bind pose skinning, mesh topology
tools, animation layers, shapes and a face rig, dialog audio with lip sync and
voice generation, and DragonBones import and export. This guide covers all of
them.

## Opening files across the two

- Keyternity opens SkelForm's `.skf` files. Inverse kinematics made in SkelForm
  is not kept: Keyternity has its own IK, so add it again. See
  [Inverse kinematics](/rigging/ik).
- A rig that uses Keyternity's additions (IK constraints, layers, shapes, audio)
  plays fully only in Keyternity and in its exports. SkelForm and its runtimes
  don't know about them.

## Using rigs in a game or app

Export to DragonBones and use a DragonBones runtime. The export bakes
Keyternity's additions into standard data, so nothing special is needed on the
other side. See [DragonBones](/export/dragonbones).

## Installing both

Keyternity keeps its settings in its own folder and installs alongside SkelForm,
not over it.

## License

Keyternity is free software under the GNU General Public License v3.0, the
license it inherits from SkelForm. The source is on
[GitHub](https://github.com/inviti8/keyternity).
